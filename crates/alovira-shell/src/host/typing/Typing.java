package alovira;

import android.annotation.TargetApi;
import android.app.Activity;
import android.content.Context;
import android.content.ContextWrapper;
import android.graphics.Insets;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.text.Editable;
import android.text.InputType;
import android.text.Selection;
import android.text.TextUtils;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.view.inspector.WindowInspector;
import java.util.concurrent.LinkedBlockingQueue;

/**
 * A view that nobody sees, which the keyboard writes into. The window of the program is none that takes text, only
 * keys. It also tells what covers the window, and where that is for screen readers. `typing.dex` is made of this file
 * by `dex.py`, and `phone.rs` calls what is public.
 */
public final class Typing extends View {
    /** What the program has not taken yet. */
    private static final LinkedBlockingQueue<String> NEWS = new LinkedBlockingQueue<>();
    /** So long a text is kept for the keyboard, which is told all of it at every letter. */
    private static final int MOST = 2000;
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static Typing here;

    /** Counts how often the program went on elsewhere, so that nothing late is written there. */
    private int round;
    private boolean open;

    private Typing(Context context) {
        super(context);
        setFocusable(true);
        setFocusableInTouchMode(true);
        setDefaultFocusHighlightEnabled(false);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        if (Build.VERSION.SDK_INT >= 30) {
            tellCovered();
        }
    }

    /**
     * Since Android 15 a program lies below the bars and the keyboard, and the window tells the program that nothing
     * covers it.
     */
    @TargetApi(30)
    private void tellCovered() {
        setOnApplyWindowInsetsListener((view, all) -> {
            int what = WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime();
            Insets i = all.getInsets(what);
            NEWS.add("I;" + i.left + ";" + i.top + ";" + i.right + ";" + i.bottom);
            return all;
        });
    }

    /** Whether this Android has what is needed. */
    public static boolean fits() {
        return Build.VERSION.SDK_INT >= 29;
    }

    /** Waits for something new. */
    public static String take() throws InterruptedException {
        return NEWS.take();
    }

    /** Adds the view to the window. */
    public static void start() {
        MAIN.post(Typing::find);
    }

    /** Shows the keyboard, for a text that begins with this round. */
    public static void show(int round) {
        MAIN.post(() -> {
            Typing view = find();
            if (view == null) {
                NEWS.add("F");
                return;
            }
            boolean fresh = !view.open || view.round != round;
            view.open = true;
            view.round = round;
            view.requestFocus();
            if (fresh) {
                view.keyboard().restartInput(view);
            }
            view.keyboard().showSoftInput(view, 0);
        });
    }

    /** Forgets the text, because the program goes on somewhere else. */
    public static void restart(int round) {
        MAIN.post(() -> {
            if (here != null && here.open) {
                here.round = round;
                here.keyboard().restartInput(here);
            }
        });
    }

    public static void hide() {
        MAIN.post(() -> {
            if (here != null && here.open) {
                here.open = false;
                here.keyboard().hideSoftInputFromWindow(here.getWindowToken(), 0);
                here.keyboard().restartInput(here);
            }
        });
    }

    /** The view in the window of the program, which is new when the system made that anew. */
    private static Typing find() {
        if (here != null && here.isAttachedToWindow()) {
            return here;
        }
        here = null;
        try {
            View window = window();
            if (window != null) {
                ViewGroup content = window.findViewById(android.R.id.content);
                Typing view = new Typing(content.getContext());
                content.addView(view, new ViewGroup.LayoutParams(1, 1));
                view.requestApplyInsets();
                here = view;
            }
        } catch (RuntimeException e) {
            // The program must not end because of it.
        }
        return here;
    }

    /** What the window of the program shows, all of it, or null while there is none. */
    public static View window() {
        for (View window : WindowInspector.getGlobalWindowViews()) {
            View content = window.findViewById(android.R.id.content);
            if (content instanceof ViewGroup && isOfActivity(content.getContext())) {
                return window;
            }
        }
        return null;
    }

    private static boolean isOfActivity(Context context) {
        while (context instanceof ContextWrapper && !(context instanceof Activity)) {
            context = ((ContextWrapper) context).getBaseContext();
        }
        return context instanceof Activity;
    }

    private InputMethodManager keyboard() {
        return (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return open;
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo info) {
        if (!open) {
            return null;
        }
        info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE;
        // It may be a password, which the keyboard must not learn.
        info.imeOptions = EditorInfo.IME_ACTION_NONE | EditorInfo.IME_FLAG_NO_ENTER_ACTION
                | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN
                | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING;
        info.initialSelStart = 0;
        info.initialSelEnd = 0;
        // The system also asks when the user takes another keyboard. The new one begins with an empty text.
        NEWS.add("N;" + round);
        return new Line(this, round);
    }

    /** What the keyboard writes through. It keeps the text since the last round, and tells how it looks after each change. */
    private static final class Line extends BaseInputConnection {
        private final Typing view;
        private final int round;
        /** Changes that belong together, and are told as one. */
        private int depth;

        Line(Typing view, int round) {
            super(view, true);
            this.view = view;
            this.round = round;
        }

        private void tell() {
            if (depth > 0 || round != view.round) {
                return;
            }
            Editable all = getEditable();
            int caret = Selection.getSelectionEnd(all);
            int start = getComposingSpanStart(all);
            int end = getComposingSpanEnd(all);
            view.keyboard().updateSelection(view, Selection.getSelectionStart(all), caret, start, end);
            NEWS.add("T;" + round + ";" + Math.min(start, end) + ";" + Math.max(start, end) + ";" + caret + ";" + all);
            // A new line can lead to another field.
            if (start == end && (all.length() > MOST || TextUtils.indexOf(all, '\n') >= 0)) {
                beginAnew();
            }
        }

        private void beginAnew() {
            MAIN.post(() -> {
                if (view.open && round == view.round) {
                    view.keyboard().restartInput(view);
                }
            });
        }

        private void press(String key, int times) {
            for (int i = 0; i < times && round == view.round; i++) {
                NEWS.add("K;" + round + ";" + key);
            }
        }

        /** Can lead to another field, so the program forgets the text at it, and so does this. */
        private boolean enter() {
            finishComposingText();
            press("Enter", 1);
            getEditable().clear();
            beginAnew();
            return true;
        }

        @Override
        public boolean beginBatchEdit() {
            depth++;
            return true;
        }

        @Override
        public boolean endBatchEdit() {
            if (depth > 0 && --depth == 0) {
                tell();
            }
            return depth > 0;
        }

        @Override
        public boolean commitText(CharSequence text, int caret) {
            boolean done = super.commitText(text, caret);
            tell();
            return done;
        }

        @Override
        public boolean setComposingText(CharSequence text, int caret) {
            boolean done = super.setComposingText(text, caret);
            tell();
            return done;
        }

        @Override
        public boolean setComposingRegion(int start, int end) {
            boolean done = super.setComposingRegion(start, end);
            tell();
            return done;
        }

        @Override
        public boolean finishComposingText() {
            boolean done = super.finishComposingText();
            tell();
            return done;
        }

        @Override
        public boolean setSelection(int start, int end) {
            boolean done = super.setSelection(start, end);
            tell();
            return done;
        }

        @Override
        public boolean deleteSurroundingText(int before, int after) {
            // What was there before the round began is only known to the program.
            int known = Math.max(0, Selection.getSelectionStart(getEditable()));
            boolean done = super.deleteSurroundingText(before, after);
            tell();
            press("Backspace", before - known);
            return done;
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            Editable all = getEditable();
            int start = Math.max(0, Selection.getSelectionStart(all));
            int known = Character.codePointCount(all, 0, start);
            boolean done = super.deleteSurroundingTextInCodePoints(Math.min(before, known), after);
            tell();
            press("Backspace", before - known);
            return done;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent e) {
            boolean down = e.getAction() == KeyEvent.ACTION_DOWN;
            switch (e.getKeyCode()) {
                case KeyEvent.KEYCODE_DEL:
                    if (down) {
                        delete();
                    }
                    return true;
                case KeyEvent.KEYCODE_ENTER:
                    return !down || enter();
                default:
                    // It is below zero for an accent that waits for its letter.
                    int sign = e.getUnicodeChar();
                    if (sign > 0 && !e.isCtrlPressed()) {
                        return !down || commitText(new String(Character.toChars(sign)), 1);
                    }
                    return super.sendKeyEvent(e);
            }
        }

        private void delete() {
            Editable all = getEditable();
            int from = Selection.getSelectionStart(all);
            int to = Selection.getSelectionEnd(all);
            if (from != to) {
                all.delete(Math.min(from, to), Math.max(from, to));
                tell();
            } else if (from > 0) {
                super.deleteSurroundingTextInCodePoints(1, 0);
                tell();
            } else {
                press("Backspace", 1);
            }
        }

        @Override
        public boolean performEditorAction(int action) {
            return enter();
        }
    }
}
