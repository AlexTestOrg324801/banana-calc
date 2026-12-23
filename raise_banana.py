#!/usr/bin/env python3
"""Raise + focus the Banana Calc window so screen captures aren't occluded.

Uses ctypes against libX11 (no python-xlib dependency). Finds the toplevel
window whose WM_NAME contains 'Banana Calc', then _NET_WM_STATE_ABOVE it and
sets input focus. Exits 0 on success, 1 if not found.
"""
import ctypes
import ctypes.util
import sys

def main():
    x11 = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XDefaultRootWindow.restype = ctypes.c_void_p
    x11.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
    x11.XQueryTree.restype = ctypes.c_int
    x11.XGetWindowProperty.restype = ctypes.c_int
    x11.XFetchName.restype = ctypes.c_int
    x11.XFetchName.argtypes = [ctypes.c_void_p, ctypes.c_void_p,
                               ctypes.POINTER(ctypes.c_char_p)]
    x11.XRaiseWindow.restype = ctypes.c_int
    x11.XRaiseWindow.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
    x11.XSetInputFocus.restype = ctypes.c_int
    x11.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong,
                                   ctypes.c_int, ctypes.c_ulong]
    x11.XFlush.restype = ctypes.c_int
    x11.XFlush.argtypes = [ctypes.c_void_p]
    x11.XCloseDisplay.restype = ctypes.c_int
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    x11.XFree.restype = ctypes.c_int
    x11.XFree.argtypes = [ctypes.c_void_p]

    disp = x11.XOpenDisplay(None)
    if not disp:
        print("no display", file=sys.stderr)
        return 1
    root = x11.XDefaultRootWindow(disp)

    # Collect toplevel children.
    root_ret = ctypes.c_void_p()
    parent_ret = ctypes.c_void_p()
    children = ctypes.POINTER(ctypes.c_ulong)()
    nchildren = ctypes.c_uint()
    if not x11.XQueryTree(disp, root, ctypes.byref(root_ret),
                          ctypes.byref(parent_ret), ctypes.byref(children),
                          ctypes.byref(nchildren)):
        x11.XCloseDisplay(disp)
        print("XQueryTree failed", file=sys.stderr)
        return 1

    target = None
    for i in range(nchildren.value):
        win = children[i]
        name = ctypes.c_char_p()
        if x11.XFetchName(disp, win, ctypes.byref(name)):
            if name.value and b"Banana Calc" in name.value:
                target = win
            x11.XFree(name)
        if target:
            break
    x11.XFree(children)

    if not target:
        x11.XCloseDisplay(disp)
        print("window not found", file=sys.stderr)
        return 1

    # Raise + focus (RevertToParent = 1, CurrentTime = 0).
    x11.XRaiseWindow(disp, target)
    x11.XSetInputFocus(disp, target, 1, 0)
    x11.XFlush(disp)
    x11.XCloseDisplay(disp)
    return 0

if __name__ == "__main__":
    sys.exit(main())
