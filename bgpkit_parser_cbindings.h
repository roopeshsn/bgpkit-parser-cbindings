#include <cstdarg>
#include <cstdint>
#include <cstdlib>
#include <ostream>
#include <new>

struct ParserWrapper;

extern "C" {

ParserWrapper *bgpkit_parser_new(const char *url);

char *bgpkit_parser_next(ParserWrapper *wrapper);

}  // extern "C"
