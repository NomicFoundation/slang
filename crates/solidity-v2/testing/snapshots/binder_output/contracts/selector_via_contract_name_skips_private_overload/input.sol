pragma solidity *;

contract A {
    function f(uint256 x) private pure returns (uint256) {
        return x;
    }

    function f() public pure returns (uint256) {
        return f(1);
    }
}

contract B {
    // The private overload is not visible from outside `A`, so `A.f`
    // resolves to the public `f`.
    function s() public pure returns (bytes4) {
        return A.f.selector;
    }
}
