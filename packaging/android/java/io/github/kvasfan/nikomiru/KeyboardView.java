// SPDX-License-Identifier: GPL-3.0-only

package io.github.kvasfan.nikomiru;

import android.content.Context;
import android.text.Editable;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;

/**
 * What the on-screen keyboard writes into (PORT-006). A NativeActivity alone
 * gets only the keys of a Latin keyboard: a Japanese one composes its text
 * through an {@link InputConnection}, which needs a view. This one is
 * invisible and passes the text on to the native side, where the field drawn
 * by Nikomiru is.
 */
final class KeyboardView extends View {
    /** The field holds a password or a key: the keyboard learns nothing. */
    boolean password;

    KeyboardView(Context context) {
        super(context);
        active(false);
    }

    /** Takes the focus only for a field: Android shows the keyboard by itself. */
    void active(boolean on) {
        setFocusable(on);
        setFocusableInTouchMode(on);
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return true;
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo info) {
        info.inputType = password
                ? InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD
                : InputType.TYPE_CLASS_TEXT;
        info.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN
                | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                | (password ? EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING : 0)
                | EditorInfo.IME_ACTION_DONE;
        info.initialSelStart = 0;
        info.initialSelEnd = 0;
        return new Connection();
    }

    /** The composition is kept by the base class; its changes are passed on. */
    private final class Connection extends BaseInputConnection {
        Connection() {
            super(KeyboardView.this, true);
        }

        /** The text being composed, as the base class keeps it. */
        private String composing() {
            Editable text = getEditable();
            int start = getComposingSpanStart(text);
            int end = getComposingSpanEnd(text);
            return start < 0 || end <= start ? "" : text.subSequence(start, end).toString();
        }

        /** Nothing typed is kept here: the field is on the native side. */
        private void forget() {
            Editable text = getEditable();
            removeComposingSpans(text);
            text.clear();
        }

        @Override
        public boolean setComposingText(CharSequence text, int cursor) {
            boolean done = super.setComposingText(text, cursor);
            NikomiruActivity.nativeCompose(composing());
            return done;
        }

        @Override
        public boolean finishComposingText() {
            String text = composing();
            forget();
            if (!text.isEmpty()) {
                NikomiruActivity.nativeCommit(text);
            }
            return true;
        }

        @Override
        public boolean commitText(CharSequence text, int cursor) {
            forget();
            NikomiruActivity.nativeCommit(text.toString());
            return true;
        }

        @Override
        public boolean setComposingRegion(int start, int end) {
            // the text already in the field is not taken back into a composition
            return true;
        }

        @Override
        public boolean deleteSurroundingText(int before, int after) {
            NikomiruActivity.nativeDelete(before, after);
            return true;
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            return deleteSurroundingText(before, after);
        }

        @Override
        public boolean performEditorAction(int action) {
            NikomiruActivity.nativeEdit("enter");
            return true;
        }

        @Override
        public boolean performContextMenuAction(int id) {
            String action = id == android.R.id.paste || id == android.R.id.pasteAsPlainText
                    ? "paste"
                    : id == android.R.id.copy ? "copy"
                    : id == android.R.id.cut ? "cut"
                    : id == android.R.id.selectAll ? "all" : null;
            if (action == null) {
                return false;
            }
            NikomiruActivity.nativeEdit(action);
            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            String key;
            switch (event.getKeyCode()) {
                case KeyEvent.KEYCODE_DEL:
                    key = "backspace";
                    break;
                case KeyEvent.KEYCODE_FORWARD_DEL:
                    key = "delete";
                    break;
                case KeyEvent.KEYCODE_ENTER:
                case KeyEvent.KEYCODE_NUMPAD_ENTER:
                    key = "enter";
                    break;
                case KeyEvent.KEYCODE_DPAD_LEFT:
                    key = "left";
                    break;
                case KeyEvent.KEYCODE_DPAD_RIGHT:
                    key = "right";
                    break;
                case KeyEvent.KEYCODE_DPAD_UP:
                    key = "up";
                    break;
                case KeyEvent.KEYCODE_DPAD_DOWN:
                    key = "down";
                    break;
                case KeyEvent.KEYCODE_TAB:
                    key = "tab";
                    break;
                default:
                    key = null;
            }
            if (event.getAction() == KeyEvent.ACTION_DOWN) {
                if (key != null) {
                    NikomiruActivity.nativeEdit(key);
                } else if (event.getUnicodeChar() != 0) {
                    NikomiruActivity.nativeCommit(
                            new String(Character.toChars(event.getUnicodeChar())));
                }
            }
            return true;
        }
    }
}
