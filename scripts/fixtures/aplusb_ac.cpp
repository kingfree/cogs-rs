#include <fstream>

int main() {
    std::ifstream in("aplusb.in");
    std::ofstream out("aplusb.out");
    long long a = 0;
    long long b = 0;
    in >> a >> b;
    out << (a + b) << '\n';
    return 0;
}
