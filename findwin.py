#!/usr/bin/env python3
"""Raise + focus the first toplevel whose name (_NET_WM_NAME or WM_NAME)
contains the needle; print its window id. No-op X error handler so windows
dying mid-scan don't kill the process (Xlib's default handler exits!)."""
import ctypes, ctypes.util, sys, time

x11 = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
x11.XDefaultRootWindow.restype = ctypes.c_void_p
x11.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
x11.XQueryTree.argtypes = [ctypes.c_void_p, ctypes.c_ulong,
                           ctypes.POINTER(ctypes.c_ulong),
                           ctypes.POINTER(ctypes.c_ulong),
                           ctypes.POINTER(ctypes.c_void_p),
                           ctypes.POINTER(ctypes.c_uint)]
x11.XFetchName.argtypes = [ctypes.c_void_p, ctypes.c_void_p,
                           ctypes.POINTER(ctypes.c_char_p)]
x11.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
x11.XInternAtom.restype = ctypes.c_ulong
x11.XGetWindowProperty.restype = ctypes.c_int
x11.XGetWindowProperty.argtypes = [
    ctypes.c_void_p, ctypes.c_ulong, ctypes.c_ulong,
    ctypes.c_long, ctypes.c_long, ctypes.c_int, ctypes.c_ulong,
    ctypes.POINTER(ctypes.c_ulong), ctypes.POINTER(ctypes.c_int),
    ctypes.POINTER(ctypes.c_ulong), ctypes.POINTER(ctypes.c_ulong),
    ctypes.POINTER(ctypes.c_void_p)]
x11.XRaiseWindow.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
x11.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong,
                               ctypes.c_int, ctypes.c_ulong]
x11.XFlush.argtypes = [ctypes.c_void_p]
x11.XFree.restype = ctypes.c_int
x11.XFree.argtypes = [ctypes.c_void_p]

EH = ctypes.CFUNCTYPE(None, ctypes.c_void_p, ctypes.c_void_p)
_h = EH(lambda d, e: None)
x11.XSetErrorHandler.restype = ctypes.c_void_p
x11.XSetErrorHandler.argtypes = [ctypes.c_void_p]
x11.XSetErrorHandler(_h)


def get_name(d, wid, net_name_atom, utf8_atom):
    # _NET_WM_NAME (UTF8) first, then legacy WM_NAME.
    atype = ctypes.c_ulong(); aformat = ctypes.c_int()
    nitems = ctypes.c_ulong(); after = ctypes.c_ulong(); data = ctypes.c_void_p()
    rc = x11.XGetWindowProperty(d, wid, net_name_atom, 0, 256, 0, utf8_atom,
                                ctypes.byref(atype), ctypes.byref(aformat),
                                ctypes.byref(nitems), ctypes.byref(after),
                                ctypes.byref(data))
    if rc == 0 and data.value and nitems.value:
        txt = ctypes.string_at(data.value, nitems.value).decode("utf-8", "replace")
        x11.XFree(data)
        return txt
    name = ctypes.c_char_p()
    if x11.XFetchName(d, wid, ctypes.byref(name)) > 0 and name.value:
        return name.value.decode("utf-8", "replace")
    return None


def main():
    needle = sys.argv[1].lower()
    d = x11.XOpenDisplay(None)
    if not d:
        print("no display", file=sys.stderr)
        sys.exit(1)
    net_atom = x11.XInternAtom(d, b"_NET_WM_NAME", 0)
    utf8_atom = x11.XInternAtom(d, b"UTF8_STRING", 0)
    root = x11.XDefaultRootWindow(d)
    rr = ctypes.c_ulong(); cw = ctypes.c_ulong(); kids = ctypes.c_void_p(); nk = ctypes.c_uint()
    if x11.XQueryTree(d, root, ctypes.byref(rr), ctypes.byref(cw),
                      ctypes.byref(kids), ctypes.byref(nk)) == 0:
        sys.exit(1)
    n = nk.value
    arr = (ctypes.c_ulong * n).from_address(kids.value)
    found = None
    for i in range(n):
        wid = arr[i]
        nm = get_name(d, wid, net_atom, utf8_atom)
        if nm and needle in nm.lower():
            found = wid
            break
    if found is None:
        sys.exit(1)
    x11.XRaiseWindow(d, found)
    x11.XSetInputFocus(d, found, 1, 0)
    x11.XFlush(d)
    time.sleep(0.5)
    x11.XRaiseWindow(d, found)
    x11.XFlush(d)
    time.sleep(0.3)
    print(found)


main()
