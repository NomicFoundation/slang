pragma solidity *;

struct S {
    uint256 a;
}

library L {
    function f(S calldata s) public pure returns (uint256) {
        return s.a;
    }

    function f(S storage s) public view returns (uint256) {
        return s.a + 1;
    }

    // A storage argument doesn't convert to calldata, so the call resolves to
    // the storage overload.
    function g(S storage s) public view returns (uint256) {
        return f(s);
    }
}
