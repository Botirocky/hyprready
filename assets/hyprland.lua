local terminal = "@terminal@"
local files = "@files@"
local scripts = "~/.config/hypr/hyprready/"
local shots = '"$(xdg-user-dir PICTURES)/Screenshots"'

hl.monitor({ output = "", mode = "preferred", position = "auto", scale = "auto" })

hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_SIZE", "24")
hl.env("ELECTRON_OZONE_PLATFORM_HINT", "auto")
hl.env("QT_QPA_PLATFORMTHEME", "qt6ct")
@nvidia_env@
hl.on("hyprland.start", function()
    hl.exec_cmd("hyprpaper")
    hl.exec_cmd("waybar")
    hl.exec_cmd("mako")
    hl.exec_cmd("systemctl --user start hyprpolkitagent")
    hl.exec_cmd("wl-paste --type text --watch cliphist store")
    hl.exec_cmd("wl-paste --type image --watch cliphist store")
    hl.exec_cmd("gsettings set org.gnome.desktop.interface color-scheme prefer-dark")
    hl.exec_cmd("gsettings set org.gnome.desktop.interface gtk-theme adw-gtk3-dark")
    hl.exec_cmd("gsettings set org.gnome.desktop.interface icon-theme Papirus-Dark")
@autostart@end)

hl.config({
    general = {
        gaps_in = 4,
        gaps_out = 10,
        border_size = 2,
        resize_on_border = true,
        layout = "dwindle",
        col = {
            active_border = { colors = { "rgb(@accent@)", "rgb(@accent2@)" }, angle = 45 },
            inactive_border = "rgb(@surface@)",
        },
    },
    decoration = {
        rounding = 10,
        shadow = { enabled = true, range = 12, render_power = 3, color = "rgba(00000055)" },
        blur = { enabled = true, size = 6, passes = 2 },
    },
    dwindle = { preserve_split = true },
    input = {
        kb_layout = "@keyboard@",
        kb_options = "@kb_options@",
        follow_mouse = 1,
        touchpad = { natural_scroll = true, tap_to_click = true },
    },
    misc = {
        disable_hyprland_logo = true,
        disable_splash_rendering = true,
        force_default_wallpaper = 0,
    },
    ecosystem = { no_update_news = true },
})

hl.curve("smooth", { type = "bezier", points = { { 0.23, 1 }, { 0.32, 1 } } })
hl.animation({ leaf = "windows", enabled = true, speed = 4, bezier = "smooth", style = "popin 90%" })
hl.animation({ leaf = "fade", enabled = true, speed = 3, bezier = "smooth" })
hl.animation({ leaf = "border", enabled = true, speed = 5, bezier = "smooth" })
hl.animation({ leaf = "layers", enabled = true, speed = 3, bezier = "smooth", style = "fade" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 4, bezier = "smooth", style = "slide" })

hl.gesture({ fingers = 3, direction = "horizontal", action = "workspace" })

hl.window_rule({ name = "ignore-maximize", match = { class = ".*" }, suppress_event = "maximize" })
hl.window_rule({
    name = "float-dialogs",
    match = { class = "^(org.pulseaudio.pavucontrol|nm-connection-editor|blueman-manager|system-config-printer|qt6ct|nwg-look)$" },
    float = true,
    center = true,
    size = "900 600",
})
hl.window_rule({
    name = "picture-in-picture",
    match = { title = "^(Picture-in-Picture|Picture in picture)$" },
    float = true,
    pin = true,
})
hl.layer_rule({ name = "launcher-blur", match = { namespace = "^(rofi)$" }, blur = true, ignore_alpha = 0.3 })

local function run(keys, command, description, flags)
    local options = flags or {}
    options.description = description
    hl.bind(keys, hl.dsp.exec_cmd(command), options)
end

run("SUPER + Return", terminal, "Open terminal")
run("SUPER + space", "rofi -show drun", "Open app launcher")
run("SUPER + E", files, "Open file manager")
@browser_bind@run("SUPER + C", "cliphist list | rofi -dmenu -p Clipboard | cliphist decode | wl-copy", "Clipboard history")
run("SUPER + L", "loginctl lock-session", "Lock screen")
run("SUPER + Escape", scripts .. "power.sh", "Power menu")
run("SUPER + slash", scripts .. "keys.sh", "Show all shortcuts")
run("SUPER + N", "makoctl mode -t do-not-disturb", "Toggle do not disturb")
run("SUPER + P", "hyprpicker -a", "Pick a color from the screen")
run("Print", "hyprshot -m region -o " .. shots, "Screenshot an area")
run("SUPER + SHIFT + S", "hyprshot -m region -o " .. shots, "Screenshot an area")
run("SHIFT + Print", "hyprshot -m output -m active -o " .. shots, "Screenshot the screen")

hl.bind("SUPER + Q", hl.dsp.window.close(), { description = "Close window" })
hl.bind("SUPER + F", hl.dsp.window.fullscreen(), { description = "Toggle fullscreen" })
hl.bind("SUPER + V", hl.dsp.window.float({ action = "toggle" }), { description = "Toggle floating" })
hl.bind("SUPER + J", hl.dsp.layout("togglesplit"), { description = "Change split direction" })
hl.bind("SUPER + S", hl.dsp.workspace.toggle_special("scratch"), { description = "Show scratchpad" })
hl.bind("SUPER + ALT + S", hl.dsp.window.move({ workspace = "special:scratch" }), { description = "Send window to scratchpad" })

for _, direction in ipairs({ "left", "right", "up", "down" }) do
    hl.bind("SUPER + " .. direction, hl.dsp.focus({ direction = direction }), { description = "Focus " .. direction })
    hl.bind("SUPER + SHIFT + " .. direction, hl.dsp.window.move({ direction = direction }), { description = "Move window " .. direction })
end
local resize = { left = { -40, 0 }, right = { 40, 0 }, up = { 0, -40 }, down = { 0, 40 } }
for direction, by in pairs(resize) do
    hl.bind("SUPER + CTRL + " .. direction, hl.dsp.window.resize({ x = by[1], y = by[2], relative = true }), { repeating = true, description = "Resize window " .. direction })
end
for i = 1, 10 do
    local code = "code:" .. (i + 9)
    hl.bind("SUPER + " .. code, hl.dsp.focus({ workspace = i }), { description = "Go to workspace " .. i })
    hl.bind("SUPER + SHIFT + " .. code, hl.dsp.window.move({ workspace = i }), { description = "Move window to workspace " .. i })
end
hl.bind("SUPER + mouse_down", hl.dsp.focus({ workspace = "e+1" }), { description = "Next workspace" })
hl.bind("SUPER + mouse_up", hl.dsp.focus({ workspace = "e-1" }), { description = "Previous workspace" })
hl.bind("SUPER + mouse:272", hl.dsp.window.drag(), { mouse = true, description = "Move window with the mouse" })
hl.bind("SUPER + mouse:273", hl.dsp.window.resize(), { mouse = true, description = "Resize window with the mouse" })

run("XF86AudioRaiseVolume", "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+", "Volume up", { locked = true, repeating = true })
run("XF86AudioLowerVolume", "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-", "Volume down", { locked = true, repeating = true })
run("XF86AudioMute", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle", "Mute", { locked = true })
run("XF86AudioMicMute", "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle", "Mute microphone", { locked = true })
run("XF86MonBrightnessUp", "brightnessctl -e4 -n2 set 5%+", "Brightness up", { locked = true, repeating = true })
run("XF86MonBrightnessDown", "brightnessctl -e4 -n2 set 5%-", "Brightness down", { locked = true, repeating = true })
run("XF86AudioPlay", "playerctl play-pause", "Play or pause", { locked = true })
run("XF86AudioNext", "playerctl next", "Next track", { locked = true })
run("XF86AudioPrev", "playerctl previous", "Previous track", { locked = true })

local user = io.open(os.getenv("HOME") .. "/.config/hypr/user.lua")
if user then
    user:close()
    require("user")
end
