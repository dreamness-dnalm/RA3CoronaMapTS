counters = {}
function exCounterSetByName(name, value)
  counters[name] = value
end
function exCounterGetByName(name)
  return counters[name] or 0
end
mock_money = {}
mock_result = nil
mock_outcomes = 0
function exPlayerGetCurrentMoney(player) return mock_money[player] or 0 end
function ExecuteAction(action, name, key, team, waypoint)
  if action == "PLAYER_GIVE_MONEY" then
    mock_money[name] = exPlayerGetCurrentMoney(name) + key
  elseif action == "PLAYER_SET_MONEY" then
    mock_money[name] = key
  elseif action == "VICTORY" or action == "DEFEAT" or action == "QUICKVICTORY" or action == "LOCALDEFEAT" then
    mock_result = action
    mock_outcomes = mock_outcomes + 1
  elseif action == "CREATE_NAMED_ON_TEAM_AT_WAYPOINT" then
    if mock_units[name] then error("duplicate mock unit: " .. name) end
    if mock_waypoints[waypoint] and strfind(team, "^[^/]+/[^/]+$") then
      mock_next_id = mock_next_id + 1
      local unit = {id=mock_next_id, kind=key, alive=true, team=team, waypoint=waypoint}
      mock_units[name] = unit
      mock_ids[unit.id] = unit
    end
  end
  print(action, name, key)
end
function mockOutcome() return mock_result end
function mockOutcomeCount() return mock_outcomes end

-- Offline fixture. Unit wrapping, tags and filter construction run in the library.
mock_guard = { id = 7, kind = "SovietMiner", alive = true }
mock_next_id = 7
mock_units = {guard=mock_guard}
mock_ids = {[7]=mock_guard}
function GetObjectByScriptName(name)
    return mock_units[name]
end
function GetObjectById(id)
    return mock_ids[id]
end
function mockUnitTeam(name) return mock_units[name].team end
mock_areas = {Goal={}}
function mockSetInside(name, area, inside)
    if not mock_units[name] then error("unknown mock unit: " .. name) end
    if not mock_areas[area] then mock_areas[area] = {} end
    if inside == 1 then mock_areas[area][mock_units[name].id] = 1
    else mock_areas[area][mock_units[name].id] = nil end
end
function EvaluateCondition(condition, unit, area)
    if condition ~= "NAMED_INSIDE_AREA" then
        error("unsupported mock condition: " .. tostring(condition))
    end
    if not mock_areas[area] then error("unknown mock area: " .. tostring(area)) end
    if type(unit) == "string" then unit = mock_units[unit] end
    if unit and unit.alive then return mock_areas[area][unit.id] == 1 end
    return false
end
function ObjectGetId(unit) return unit.id end
function ObjectIsAlive(unit) return unit.alive end
function CreateObjectFilter(config) return config end
function ObjectTestTargetObjectWithFilter(reference, unit, filter)
    if filter.IncludeThing then
        for i=1,getn(filter.IncludeThing) do
            if filter.IncludeThing[i] == unit.kind then return true end
        end
        return false
    end
    return true
end
mock_frame = 0
function GetFrame() return mock_frame end
LoggerModule = {}
function LoggerModule.trace(source, text) end
function LoggerModule.debug(source, text) end
function LoggerModule.error(source, text) error(source .. ": " .. text) end
function ObjectFindObjects(reference, area, filter)
    if area.Radius > 0 and ObjectTestTargetObjectWithFilter(reference, mock_guard, filter) then
        return {mock_guard}, 1
    end
    return {}, 0
end
mock_waypoints = {Entry={0,0,0}}
mock_rally = {}
function exWaypointSetPos(name,x,y,z) mock_waypoints[name] = {x,y,z} end
function exWaypointGetPos(name) return mock_waypoints[name] end
function exObjectSetRallyPointPos(id,x,y,z) mock_rally[id] = {x,y,z} end
function exObjectGetRallyPointPos(id) return mock_rally[id] end

-- Global UI writes affect existing players and defaults for future players.
mock_buttons = {}
mock_dialogs = {}
function mockUI(player)
    if not mock_buttons[player] then
        local slots = {}
        mock_buttons[player] = slots
        if player ~= "*" then
            for i,b in mock_buttons["*"] do
                slots[i] = {texture=b.texture, text=b.text, visible=b.visible, enabled=b.enabled}
            end
            mock_dialogs[player] = mock_dialogs["*"]
        end
    end
    return mock_buttons[player]
end
mockUI("*")
function exCenterTopBtnShowForPlayer(player, slot, texture, text)
    local slots = mockUI(player)
    slots[slot] = {texture=texture, text=text, visible=1, enabled=1}
end
function exCenterTopBtnShow(slot, texture, text)
    for player,slots in mock_buttons do exCenterTopBtnShowForPlayer(player,slot,texture,text) end
end
function exCenterTopBtnSetEnableForPlayer(player, slot, value)
    mockUI(player)[slot].enabled = value
end
function exCenterTopBtnSetVisibilityForPlayer(player, slot, value)
    mockUI(player)[slot].visible = value
end
function exCenterTopBtnSetEnable(slot, value)
    for player,slots in mock_buttons do
        if slots[slot] then slots[slot].enabled = value end
    end
end
function exCenterTopBtnSetVisibility(slot, value)
    for player,slots in mock_buttons do
        if slots[slot] then slots[slot].visible = value end
    end
end
function mockTopClick(player, slot)
    local button = mockUI(player)[slot]
    if not button or button.enabled ~= 1 or button.visible ~= 1 or not onCenterTopBtnClickEvent then return 0 end
    onCenterTopBtnClickEvent(player, slot, 0)
    return 1
end
function exShowCustomBtnChoiceDialogForPlayer(player,id,title,a,b,c,d,e,f,g)
    mockUI(player)
    mock_dialogs[player] = {id=id,title=title,options={a,b,c,d,e,f,g}}
end
function exShowCustomBtnChoiceDialog(id,title,a,b,c,d,e,f,g)
    for player,slots in mock_buttons do
        exShowCustomBtnChoiceDialogForPlayer(player,id,title,a,b,c,d,e,f,g)
    end
end
function exHideCustomBtnChoiceDialogForPlayer(player)
    mockUI(player)
    mock_dialogs[player] = nil
end
function exHideCustomBtnChoiceDialog() mock_dialogs = {} end
function mockChoose(player,index)
    mockUI(player)
    local dialog = mock_dialogs[player]
    if not dialog or not dialog.options[index] or dialog.options[index] == "" or not onUserBtnChoiceDialogEvent then return 0 end
    mock_dialogs[player] = nil
    onUserBtnChoiceDialogEvent(player,index,dialog.id)
    return 1
end
