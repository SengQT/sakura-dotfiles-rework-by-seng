local any
any = setmetatable({}, {
    __index = function() return any end,
    __call = function() return any end,
    __concat = function() return "" end,
})
local windows, active, log, press, enabled, down = {}, nil, {}, {}, {}, {}

local function window(name, workspace, x, class)
    return { address = "0x" .. name, title = name, class = class or name, pid = 42, hidden = false,
             workspace = type(workspace) == "string" and { name = workspace } or { id = workspace, name = tostring(workspace) }, at = { x = x, y = 0 } }
end

local dsp = setmetatable({
    focus = function(o) return "focus " .. tostring(o.window) end,
    event = function(data) return data end,
    window = setmetatable({
        close = function() return "close" end,
        move = function(o) return ("move %s %s %s"):format(o.window or "active", o.workspace, tostring(o.follow)) end,
    }, { __index = function() return any end }),
}, { __index = function() return any end })

hl = setmetatable({
    dsp = dsp,
    get_active_workspace = function() return { id = 2 } end,
    get_active_window = function() return active end,
    get_windows = function(filter)
        local found = {}
        for _, w in ipairs(windows) do
            if not (filter and filter.class) or w.class == filter.class then found[#found + 1] = w end
        end
        return found
    end,
    is_key_down = function(key) return down[key] or false end,
    exec_cmd = function(command) log[#log + 1] = command end,
    dispatch = function(d)
        log[#log + 1] = d
        for i, w in ipairs(windows) do
            if d == "focus address:" .. w.address then
                active = w
                table.insert(windows, 1, table.remove(windows, i))
                break
            end
        end
    end,
    bind = function(keys, action, options)
        press[keys] = action
        if options and options.release then assert(options.transparent, keys .. " never fires after another shortcut") end
        return { set_enabled = function(_, on) enabled[keys] = on end }
    end,
}, { __index = function() return any end })
dofile(arg[1])

local function expect(want, ...)
    log = {}
    for _, key in ipairs({ ... }) do press[key]() end
    local got = table.concat(log, "; ")
    assert(got == want, ("wanted %q, got %q"):format(want, got))
end

windows = { window("c", 3, 5), window("a", 1, 5), window("scratch", "special:magic", 5), window("b2", 2, 900), window("b1", 2, 5) }
active = windows[2]
expect("windows open 1 0xa 0xb1 0xb2 0xc; windows close; focus address:0xb1", "SUPER + TAB", "Super_L")
expect("windows open 2 0xa 0xb1 0xb2 0xc; windows select 3; windows select 0; windows close; focus address:0xa",
    "SUPER + TAB", "SUPER + TAB", "SUPER + TAB", "Super_L")
expect("windows open 3 0xa 0xb1 0xb2 0xc; windows select 2; windows close; focus address:0xb2",
    "ALT + SHIFT + TAB", "ALT + SHIFT + TAB", "Alt_L")
expect("", "Super_L")
down["Super_L"] = true
expect("windows open 3 0xa 0xb1 0xb2 0xc", "SUPER + TAB", "TAB")
down["Super_L"] = nil
expect("windows close; focus address:0xc", "TAB")
for _, w in ipairs(windows) do if w.title == "b2" then active = w end end
press["SUPER + TAB"]()
assert(enabled["Escape"] and enabled["Return"])
expect("windows close", "Escape", "Super_L")
assert(not enabled["Escape"] and not enabled["Return"] and active.title == "b2")
press["SUPER + TAB"]()
expect("windows close; focus address:0xc", "Return", "Super_L")
press["SUPER + TAB"]()
log = {}
sakuraPickWindow("0xa")
press["Super_L"]()
assert(table.concat(log, "; ") == "windows close; focus address:0xa")
press["SUPER + TAB"]()
for i, w in ipairs(windows) do if w.title == "b1" then table.remove(windows, i) end end
expect("windows close", "Super_L")
windows = { window("gone", "special:hidden", 0), window("here", 2, 0) }
active = windows[2]
expect("windows open 1 0xhere 0xgone; windows close; move address:0xgone 2 nil; focus address:0xgone", "SUPER + TAB", "Super_L")
expect("move active special:hidden false", "SUPER + H")
active = window("flicky", 1, 0)
expect("close", "SUPER + H")
windows, active = {}, nil
expect("", "SUPER + TAB", "Super_L", "SUPER + H")

windows = { window("chat", 1, 0, "org.telegram.desktop") }
active = windows[1]
expect("Telegram -quit", "SUPER + C")
windows[2] = window("photo", 1, 0, "org.telegram.desktop")
expect("close", "SUPER + C")
active = window("flicky", 1, 0)
expect("kill 42", "SUPER + C")
active = window("kitty", 1, 0)
expect("close", "SUPER + C")
print("window keys ok")
