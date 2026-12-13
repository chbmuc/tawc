package me.phie.tawc.dev

import android.hardware.input.InputManager
import android.os.Build
import android.view.InputDevice
import android.view.KeyCharacterMap
import android.view.KeyEvent
import me.phie.tawc.compositor.KeyboardLayoutWatcher

/**
 * What Android's physical-keyboard layout does, without pressing keys
 * (notes/input.md "Keyboard layout"):
 *
 * | Action | Args | Effect |
 * |--------|------|--------|
 * | `keyboard-layout` | — | per physical keyboard: its name, each key position the layout remaps (`location -> keycode`), and what every keycode types (plain, shift, altgr, shift+altgr; `dead:` for dead keys) |
 */
internal object KeyboardActions {
    fun registerAll() {
        ActionRegistry.register("keyboard-layout", KeyboardLayoutAction)
    }

    private object KeyboardLayoutAction : BrokerAction {
        override fun run(args: Map<String, String>, ctx: ActionContext): Int {
            val im = ctx.appContext.getSystemService(InputManager::class.java)
                ?: run {
                    ctx.err("keyboard-layout: no InputManager")
                    return 1
                }
            val keyboards = ArrayList<InputDevice>()
            for (id in im.inputDeviceIds) {
                val device = im.getInputDevice(id) ?: continue
                if (!device.isVirtual && device.keyboardType == InputDevice.KEYBOARD_TYPE_ALPHABETIC) {
                    keyboards += device
                }
            }
            if (keyboards.isEmpty()) ctx.out("no physical keyboard")
            for (device in keyboards) {
                ctx.out("device ${device.id} '${device.name}'")
                // getKeyCodeForKeyLocation is API 34+.
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                    for (loc in 1..KeyEvent.getMaxKeyCode()) {
                        val mapped = device.getKeyCodeForKeyLocation(loc)
                        if (mapped != loc && mapped != KeyEvent.KEYCODE_UNKNOWN) {
                            ctx.out("  remap ${name(loc)} -> ${name(mapped)}")
                        }
                    }
                }
                val keys = KeyboardLayoutWatcher.describe(device.keyCharacterMap)
                for (i in keys.indices step 5) {
                    val chars = (1..4).joinToString(" ") { char(keys[i + it]) }
                    ctx.out("  ${name(keys[i])}: $chars")
                }
            }
            return 0
        }

        private fun name(code: Int) = KeyEvent.keyCodeToString(code).removePrefix("KEYCODE_")

        private fun char(value: Int): String = when {
            value == 0 -> "-"
            value and KeyCharacterMap.COMBINING_ACCENT != 0 ->
                "dead:U+%04X".format(value and KeyCharacterMap.COMBINING_ACCENT_MASK)
            value < 0x20 -> "U+%04X".format(value)
            else -> String(Character.toChars(value))
        }
    }
}
