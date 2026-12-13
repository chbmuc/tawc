package me.phie.tawc.compositor

import android.content.Context
import android.hardware.input.InputManager
import android.os.Handler
import android.os.Looper
import android.view.InputDevice
import android.view.KeyCharacterMap
import android.view.KeyEvent

/**
 * Gives Wayland clients the physical keyboard's Android layout (Settings →
 * physical keyboard), which otherwise only Android-side text (the
 * terminal) follows: the compositor turns what each keycode types, read
 * from the device's [KeyCharacterMap], into its XKB keymap. Follows the
 * keyboard last typed on, re-reads on layout changes, and falls back to
 * the default `us` keymap with no physical keyboard. See notes/input.md
 * ("Keyboard layout").
 */
class KeyboardLayoutWatcher(context: Context) : InputManager.InputDeviceListener {
    private val inputManager = context.getSystemService(InputManager::class.java)
    private val handler = Handler(Looper.getMainLooper())
    /** The keyboard whose layout the compositor has, or null for none. */
    private var device: Int? = null
    private var sent: IntArray? = null

    fun start() {
        val im = inputManager ?: return
        im.registerInputDeviceListener(this, handler)
        publish(firstKeyboard())
    }

    fun stop() {
        inputManager?.unregisterInputDeviceListener(this)
        device = null
        sent = null
    }

    /** A hardware key is about to go out: switch to its keyboard's
     *  layout first if that is a different physical keyboard. Main thread. */
    fun onKey(event: KeyEvent) {
        if (event.deviceId == device) return
        event.device?.takeIf(::isKeyboard)?.let { publish(it) }
    }

    override fun onInputDeviceAdded(deviceId: Int) {
        if (device == null) publish(firstKeyboard())
    }

    override fun onInputDeviceRemoved(deviceId: Int) {
        if (deviceId == device) publish(firstKeyboard())
    }

    /** Also how a layout change in Android's settings arrives. */
    override fun onInputDeviceChanged(deviceId: Int) {
        if (deviceId == device || device == null) publish(firstKeyboard(prefer = deviceId))
    }

    private fun publish(keyboard: InputDevice?) {
        device = keyboard?.id
        val layout = keyboard?.let { describe(it.keyCharacterMap) } ?: IntArray(0)
        if (layout contentEquals sent) return
        sent = layout
        NativeBridge.nativeSetKeyboardLayout(layout)
    }

    private fun firstKeyboard(prefer: Int? = null): InputDevice? {
        val im = inputManager ?: return null
        prefer?.let { im.getInputDevice(it) }?.takeIf(::isKeyboard)?.let { return it }
        return im.inputDeviceIds.asSequence().mapNotNull { im.getInputDevice(it) }.firstOrNull(::isKeyboard)
    }

    private fun isKeyboard(device: InputDevice): Boolean =
        !device.isVirtual && device.keyboardType == InputDevice.KEYBOARD_TYPE_ALPHABETIC

    companion object {
        private const val SHIFT = KeyEvent.META_SHIFT_ON or KeyEvent.META_SHIFT_LEFT_ON
        private const val ALTGR = KeyEvent.META_ALT_ON or KeyEvent.META_ALT_RIGHT_ON

        /** `[keycode, plain, shift, altgr, shift+altgr]` per key that
         *  types anything, as `nativeSetKeyboardLayout` takes it. */
        fun describe(kcm: KeyCharacterMap): IntArray {
            val out = ArrayList<Int>()
            for (code in 1..KeyEvent.getMaxKeyCode()) {
                val chars = intArrayOf(
                    kcm.get(code, 0),
                    kcm.get(code, SHIFT),
                    kcm.get(code, ALTGR),
                    kcm.get(code, SHIFT or ALTGR),
                )
                if (chars.all { it == 0 }) continue
                out += code
                chars.forEach { out += it }
            }
            return out.toIntArray()
        }
    }
}
