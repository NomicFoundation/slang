pragma solidity *;

abstract contract A {
    function f(uint256 y) internal virtual returns (uint256);
}

contract B {
    function f(uint256 x) internal virtual returns (uint256) {
        return x;
    }

    function f(string memory s) internal virtual returns (uint256) {
        return bytes(s).length;
    }
}

contract C is B, A {
    // `A.f` has no body, so `super.f` skips it and resolves to the
    // `uint256` overload of `B.f`.
    function f(uint256 z) internal override(A, B) returns (uint256) {
        return super.f({x: z});
    }
}
