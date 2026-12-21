counters = {}
function exCounterSetByName(name, value)
  counters[name] = value
end
function exCounterGetByName(name)
  return counters[name] or 0
end
function ExecuteAction(action, name, key)
  print(action, name, key)
end

-- Offline fixture. Unit wrapping, tags and filter construction run in the library.
mock_guard = { id = 7, kind = "SovietMiner", alive = true }
function GetObjectByScriptName(name)
    if name == "guard" then return mock_guard end
    return nil
end
function GetObjectById(id)
    if id == mock_guard.id then return mock_guard end
    return nil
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
mock_waypoints = {}
mock_rally = {}
function exWaypointSetPos(name,x,y,z) mock_waypoints[name] = {x,y,z} end
function exWaypointGetPos(name) return mock_waypoints[name] end
function exObjectSetRallyPointPos(id,x,y,z) mock_rally[id] = {x,y,z} end
function exObjectGetRallyPointPos(id) return mock_rally[id] end
