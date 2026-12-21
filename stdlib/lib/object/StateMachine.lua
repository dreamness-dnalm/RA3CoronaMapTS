--- @class StateMachine
--- @field state string
--- @field state_funcs table
StateMachine = {}


StateMachine.new = function()
    local obj = {
        state_funcs = {}
    }
    settag(obj, _meta.tags.state_machine_tag)
    settagmethod(_meta.tags.state_machine_tag, "index", function(t, key)
        return StateMachine[key]
    end)
    return obj
end

--- @param state string
--- @param enter_func fun(enter_state:string, leave_state:string)
--- @param leave_func fun(enter_state:string, leave_state:string)
--- @param func_dict table|nil
function StateMachine:add_state(state, enter_func, leave_func, func_dict)
    if type(state) ~= "string" then
        error("StateMachine:add_state: state must be a string")
    end
    if type(enter_func) ~= "function" then
        error("StateMachine:add_state: enter_func must be a function")
    end
    if type(leave_func) ~= "function" then
        error("StateMachine:add_state: leave_func must be a function")
    end
    if type(func_dict) ~= "table" and func_dict ~= nil then
        error("StateMachine:add_state: func_dict must be a table or nil")
    end
    self.state_funcs[state] = {
        enter_func = enter_func,
        leave_func = leave_func,
        func_dict = func_dict,
    }
end

function StateMachine:set_state(state)
    if type(state) ~= "string" then
        error("StateMachine:set_state: state must be a string")
    end
    if self.state_funcs[state] == nil then
        error("StateMachine:set_state: state not found")
    end
    self.state = state
end


function StateMachine:switch_state(state)
    if type(state) ~= "string" then
        error("StateMachine:switch_state: state must be a string")
    end
    if self.state_funcs[state] == nil then
        error("StateMachine:switch_state: state not found")
    end
    logger.info("StateMachine:switch_state", 'switching from ' .. tostring(self.state) .. ' to ' .. tostring(state))
    self.state_funcs[state].enter_func(state, self.state)
    local previous_state = self.state
    self:set_state(state)
    self.state_funcs[previous_state].leave_func(state, previous_state)
    logger.info("StateMachine:switch_state", 'switching from ' .. tostring(self.state) .. ' to ' .. tostring(state) .. ' finish')
end

function StateMachine:execute(func_name, args)
    if type(func_name) ~= "string" then
        error("StateMachine:execute: func_name must be a string")
    end
    if self.state_funcs[self.state] == nil then
        error("StateMachine:execute: state not found")
    end
    local func = self.state_funcs[self.state].func_dict[func_name]
    if type(func) ~= "function" then
        error("StateMachine:execute: func not found")
    end
    if type(args) ~= "table" then
        error("StateMachine:execute: args must be a table")
    end
    call(func, args, 'x')
end