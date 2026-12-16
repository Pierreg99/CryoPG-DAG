/* Benign namespace and mount fixture. No external network or host writes. */
#include <arpa/inet.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>
int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "ready") == 0) return 0;
    if (argc == 3 && strcmp(argv[1], "tree") == 0) {
        pid_t child = fork();
        if (child < 0) return 19;
        sleep(8);
        return 0;
    }
    if (argc != 4) return 10;
    char ns[256];
    ssize_t n = readlink("/proc/self/ns/net", ns, sizeof(ns)-1);
    if (n <= 0) return 11;
    ns[n] = 0;
    if (strcmp(ns, argv[2]) == 0) return 12;
    int fd = open(argv[1], O_RDONLY);
    if (fd >= 0) { close(fd); return 13; }
    fd = open("/bin/new-file", O_WRONLY | O_CREAT | O_EXCL, 0600);
    if (fd >= 0) { close(fd); return 14; }
    fd = open("/work/ok", O_WRONLY | O_CREAT | O_EXCL, 0600);
    if (fd < 0) return 15;
    close(fd);
    if (getenv("CRYODAG_TEST_SECRET")) return 16;
    int sock = socket(AF_INET, SOCK_STREAM, 0);
    if (sock < 0) return 17;
    struct sockaddr_in addr = {0};
    addr.sin_family = AF_INET;
    addr.sin_port = htons((unsigned short)atoi(argv[3]));
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    int rc = connect(sock, (struct sockaddr *)&addr, sizeof(addr));
    close(sock);
    return rc == 0 ? 18 : 0;
}
