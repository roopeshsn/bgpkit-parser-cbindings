#include <stdio.h>

extern void* bgpkit_parser_new(const char* url);
extern char* bgpkit_parser_next(void* parser);

int main() {
    void* parser = bgpkit_parser_new("./c_tests/updates.bz2");

    if (parser == NULL) {
        printf("Failed to create parser\n");
        return 1;
    }

    printf("Parser successfully created!\n");

    char* elem;
    while ((elem = bgpkit_parser_next(parser)) != NULL) {
        printf("%s\n", elem);
        // bgpkit_string_free(elem);
    }

    return 0;
}
