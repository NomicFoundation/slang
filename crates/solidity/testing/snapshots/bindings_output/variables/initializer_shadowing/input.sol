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

    function outer_local_shadowing() public returns (uint) {
        uint x = 1;
        {
            uint x = x + 1;
            return x;
        }
    }
}
