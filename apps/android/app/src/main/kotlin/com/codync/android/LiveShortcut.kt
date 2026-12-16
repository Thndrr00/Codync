package com.codync.android

import android.content.Context
import android.content.Intent
import android.util.Log
import androidx.core.content.pm.ShortcutInfoCompat
import androidx.core.content.pm.ShortcutManagerCompat
import androidx.core.graphics.drawable.IconCompat

// The app icon's "Talk to Codync" shortcut, while a computer is paired.

/** The app icon's "Talk to Codync" shortcut. */
internal object LiveShortcut {
    const val ACTION = "com.codync.android.action.TALK"
    private const val ID = "talk"

    /** Published while a computer is paired; the launcher keeps it until the next account without one. */
    fun publish(context: Context, paired: Boolean) {
        runCatching {
            if (!paired) ShortcutManagerCompat.removeDynamicShortcuts(context, listOf(ID))
            else ShortcutManagerCompat.pushDynamicShortcut(context, ShortcutInfoCompat.Builder(context, ID)
                .setShortLabel("Talk to Codync")
                .setLongLabel("Talk to Codync")
                .setIcon(IconCompat.createWithResource(context, com.codync.android.design.R.drawable.sf_waveform))
                .setIntent(Intent(ACTION).setClass(context, MainActivity::class.java)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)).build())
        }.onFailure { Log.w("Codync", "Couldn't publish the Talk to Codync shortcut", it) }
    }
}
