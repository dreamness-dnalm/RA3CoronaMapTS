from pathlib import Path
import re
root = Path(__file__).resolve().parents[1]/'stdlib'
files = {p.name:p for p in (root/'lib').rglob('*.lua')}
import json
meta=json.loads((root/'lib/.lib_meta.json').read_text(encoding='utf8'))
def walk(node):
    if not node['IsIncluded']: return
    if node['FileType']=='lua':
        phase='once' if node['RunOnce'] else 'frame'
        if not node['IsEnabled']:
            assert node['RunOnce'], 'disabled periodic scripts require a separate execution mode'
            phase='disabled'
        yield files[node['FileName']],phase
    else:
        for child in sorted(node['Children'],key=lambda x:x['OrderNum']):
            yield from walk(child)
steps=list(walk(meta))
order=[p for p,once in steps]
(root/'order.txt').write_text(''.join(phase+' '+p.relative_to(root).as_posix()+'\n' for p,phase in steps),encoding='utf8')
api={}
fields={}
native={}
param_names={}
for p in sorted((root/'origin_funcs').glob('*.lua'))+order:
    if p.name=='lua4_func.lua' or 'future' in p.name: continue
    current=None
    docs=[]
    for line in p.read_text(encoding='utf-8-sig').splitlines():
        if line.strip().startswith('--'):
            kind=re.search(r'@class\s+(\w+)',line)
            if kind: current=kind[1]
            field=re.search(r'@field\s+(\w+)\s+([\w|.\[\]]+)',line)
            if current and field and p in order:
                fields[current+'.'+field[1]]=field[2]
            docs.append(line)
            continue
        m=re.match(r'\s*(?:function\s+([\w.:]+)|([\w.]+)\s*=\s*function)\s*\(([^)]*)\)',line)
        if m:
            name=m[1] or m[2]
            if p in order and '.' not in name and ':' not in name: continue
            types=dict(re.findall(r'@param\s+(\w+)\s+([\w?\[\]|.]+)','\n'.join(docs)))
            ret=re.search(r'@return\s+([\w?\[\]|.]+)','\n'.join(docs))
            args=[a.strip() for a in m[3].split(',') if a.strip()]
            api[name]=' '.join([name,ret[1] if ret else 'unknown']+[types.get(a,'unknown') if a!='...' else '...' for a in args])
            if p not in order: native[name]=api[name]; param_names[name]=args
        if line.strip(): docs=[]; current=None
for name in ['get_unit_from_id','get_unit_from_name','get_unit_from_table','build_unit']:
    key='UnitHelper.'+name
    api[key]=api[key].replace(' Unit ',' Unit|nil ')
fields['Color.name']='string|nil'
fields['Filter.system_filter']='SystemFilter'
fields.update({'Vector.x':'number','Vector.y':'number','Vector.z':'number'})
fields.update({'MapEvent.event_type':'string','MapEvent.frame_number':'number','MapEvent.seq':'number','MapEvent.source':'any','MapEvent.payload':'table|nil'})
api['GetFrame']='GetFrame number'
api['SchedulerModule.call_every_x_frame']='SchedulerModule.call_every_x_frame number function number number|nil table|nil'
api['Filter:is_pass']='Filter:is_pass boolean|nil Unit Unit|nil'
api['Filter:filter_units']='Filter:filter_units Unit[]|nil,number|nil AreaConfig Unit|nil'
api.update({
    'UnitHelper.get_unit_from_table':'UnitHelper.get_unit_from_table Unit|nil SystemUnitTable|nil',
    'FilterBuilder:set_rule':'FilterBuilder:set_rule FilterBuilder FilterRuleEnum|nil',
    'FilterBuilder:add_exclude_things':'FilterBuilder:add_exclude_things FilterBuilder ThingEnum[]|ThingEnum',
    'FilterModule.is_unit_pass_filter':'FilterModule.is_unit_pass_filter boolean|nil SystemUnitTable SystemUnitTable|nil SystemFilter',
    'FilterModule.filter_units':'FilterModule.filter_units SystemUnitTable[]|nil,number|nil SystemUnitTable|nil AreaConfig SystemFilter|nil',
    'UnitRallyModule.get_rally_pos':'UnitRallyModule.get_rally_pos number|nil,number|nil,number|nil number',
    'TeamModule.get_members':'TeamModule.get_members table|nil,number TeamEnum',
    'MissionHotSpotModule.is_active':'MissionHotSpotModule.is_active number|nil string',
    'MissionHotSpotModule.link':'MissionHotSpotModule.link unknown string boolean SystemUnitTable|string|nil string|nil',
    'SpecialPowerModule.is_ready':'SpecialPowerModule.is_ready number|nil PlayerEnum SpecialPowerEnum',
    'UnitModelStateModule.is_unit_has_model_state':'UnitModelStateModule.is_unit_has_model_state number|nil string|SystemUnitTable string',
    'exWaypointGetPos':'exWaypointGetPos number[]|nil string',
    'WaypointModule.get_position':'WaypointModule.get_position number|nil,number|nil,number|nil string',
    'exIsLooseOreEnable':'exIsLooseOreEnable number',
    'exObjectGetRallyPointPos':'exObjectGetRallyPointPos number[]|nil number',
    'SetWorldBuilderThisPlayer':'SetWorldBuilderThisPlayer PlayerEnum any',
    'GameModule.to_ra3_boolean':'GameModule.to_ra3_boolean boolean any',
    'GameModule.from_ra3_boolean':'GameModule.from_ra3_boolean number|nil any',
    'GameModule.set_world_builder_this_player':'GameModule.set_world_builder_this_player PlayerEnum|nil PlayerEnum',
    'WorldModule.get_terrain_height':'WorldModule.get_terrain_height number|nil number number',
    'WorldModule.get_terrain_texture_name':'WorldModule.get_terrain_texture_name string|nil number number',
})
# Reviewed signatures for tagged objects and Lua functions with multiple returns.
for signature in (root/'contracts.txt').read_text(encoding='utf8').splitlines():
    if signature.strip() and not signature.startswith('#'):
        api[signature.split()[0]]=signature
param_names['ObjectLoadAttributeModifier']=['unit','modifier','frames']
param_names['ObjectGetValue']=['unit_table','producer','cost']
declarations=[]
for name in sorted(native):
    _,ret,*types=api[name].split()
    params=[]
    for index,(arg,t) in enumerate(zip(param_names[name],types,strict=True)):
        if t=='...': params.append('...args: any[]');continue
        if not re.fullmatch(r'[a-zA-Z_]\w*',arg) or arg in ('function','return','frame','nil','false','true','if','else','let','const','prove'):arg=f'arg{index}'
        if t.endswith('?'):arg+='?';t=t[:-1]
        params.append(f'{arg}: {t}')
    if ',' in ret: ret='['+ret+']'
    declarations.append(f'declare function {name}({", ".join(params)}): {ret};')
(root/'native').mkdir(exist_ok=True)
(root/'native/engine.d.ts').write_text('\n'.join(declarations)+'\n',encoding='utf8')
(root/'fields.txt').write_text(''.join(f'{k} {v}\n' for k,v in sorted(fields.items())),encoding='utf8')

(root/'api.txt').write_text('\n'.join(sorted(api.values()))+'\n',encoding='utf8')
print(len(order),len(api))

# Only expose direct, named fields of enum tables.
enums=set()
for p in order:
    if p.parent.name!='enums' and p.name not in ('LoggerModule.lua','MissionModule.lua','TextureModule.lua','ProtocolModule.lua','KeyboardModule.lua','EventSys.lua','RadarEventModule.lua','ProductionQueueModule.lua','FilterModule.lua','TeamModule.lua','AllegianceModule.lua','ColorUtil.lua','UnitHighlightModule.lua','UnitAttackModule.lua','WinAndFailedHelper.lua'): continue
    table=None
    for line in p.read_text(encoding='utf-8-sig').splitlines():
        m=re.match(r'^([A-Za-z_]\w*)\s*=\s*\{',line)
        if m: table=m[1] if m[1].endswith("Enum") or m[1]=="EventSys_EventType" else None
        if line.startswith('}'): table=None
        m=re.match(r'^\s+([A-Za-z_]\w*)\s*=',line)
        if table and m: enums.add(table+'.'+m[1])
(root/'enums.txt').write_text('\n'.join(sorted(enums))+'\n',encoding='utf8')
print(len(enums))

# Reload scripts in deployment order. The disabled archive runner is enabled by ArchiveModule.
reload_files = [p.name for p,phase in steps if phase!='disabled' and p.name!='lua_lib_auto_load.lua']
(root/'modules/lua_lib_auto_load.ts').write_text('''// Generated from the deployment manifest by tools/import.py.
declare function getglobal(key: string): any;

if (getglobal("LuaLib_DisableSaveFeature")) {
    exDisableWBScript("lua_lib_auto_load.lua");
}
if (getglobal("_meta") == nil) {
    const scripts = [
''' + ',\n'.join('        '+json.dumps(name) for name in reload_files) + '''
    ];
    for (const name of scripts) { exEnableWBScript(name); }
}
''',encoding='utf8')
