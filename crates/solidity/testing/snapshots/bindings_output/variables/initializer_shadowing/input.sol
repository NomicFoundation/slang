contract T {
    struct L {
        int256 amount;
    }
    mapping(address => L) public locked;
    int256 public pair;

    function f(address a) public returns (int256) {
        int256 locked = locked[a].amount;
        (int256 pair, int256 other) = (pair, locked);
        return locked + pair + other;
    }
}
