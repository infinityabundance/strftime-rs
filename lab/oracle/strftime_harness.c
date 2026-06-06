/* Oracle harness: link upstream tzcode strftime.c, feed EXPLICIT struct tm rows
 * (decoupled from localtime), and print "retlen|output" per stdin line.
 * Line format:  sec min hour mday mon year wday yday isdst gmtoff zone \t FORMAT
 * zone token "EMPTY" → tm_zone = "".  */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
size_t strftime(char *restrict, size_t, const char *restrict, const struct tm *restrict);
int main(void) {
  char line[8192];
  while (fgets(line, sizeof line, stdin)) {
    char *tab = strchr(line, '\t');
    if (!tab) continue;
    *tab = 0;
    char *fmt = tab + 1;
    char *nl = strchr(fmt, '\n');
    if (nl) *nl = 0;
    struct tm tm;
    memset(&tm, 0, sizeof tm);
    char zone[128] = {0};
    long gmtoff = 0;
    sscanf(line, "%d %d %d %d %d %d %d %d %d %ld %127s",
           &tm.tm_sec, &tm.tm_min, &tm.tm_hour, &tm.tm_mday, &tm.tm_mon,
           &tm.tm_year, &tm.tm_wday, &tm.tm_yday, &tm.tm_isdst, &gmtoff, zone);
    if (strcmp(zone, "EMPTY") == 0) zone[0] = 0;
    tm.tm_gmtoff = gmtoff;
    tm.tm_zone = zone;
    char buf[2048];
    size_t r = strftime(buf, sizeof buf, fmt, &tm);
    printf("%zu|%s\n", r, buf);
  }
  return 0;
}
