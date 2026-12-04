/* Given the native result stream, every registered export must replay exactly. */
static int replay(HMODULE dll, const char *path) {
    (void)dll; (void)path;
    (void)fprintf(stderr, "Replay and 49 additional UDFs are not implemented yet.\n");
    return 1;
}
