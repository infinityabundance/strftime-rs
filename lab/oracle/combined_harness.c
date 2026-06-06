/* Combined oracle: tzalloc + localtime_rz + strftime (all upstream tzcode).
 * Input lines: "zone timestamp \t FORMAT".  Output: the formatted string. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef void *timezone_t;
timezone_t tzalloc(char const *);
struct tm *localtime_rz(timezone_t, time_t const *, struct tm *);
size_t strftime(char *restrict, size_t, const char *restrict, const struct tm *restrict);
int main(void) {
  char line[8192];
  while (fgets(line, sizeof line, stdin)) {
    char *tab = strchr(line, '\t'); if (!tab) continue; *tab = 0;
    char *fmt = tab + 1; char *nl = strchr(fmt, '\n'); if (nl) *nl = 0;
    char zone[256]; long long ts;
    if (sscanf(line, "%255s %lld", zone, &ts) != 2) continue;
    timezone_t tz = tzalloc(zone); if (!tz) { printf("TZALLOC_FAIL\n"); continue; }
    time_t t = (time_t) ts; struct tm tm;
    if (!localtime_rz(tz, &t, &tm)) { printf("LOCALTIME_ERR\n"); continue; }
    char buf[2048]; strftime(buf, sizeof buf, fmt, &tm);
    printf("%s\n", buf);
  }
  return 0;
}
