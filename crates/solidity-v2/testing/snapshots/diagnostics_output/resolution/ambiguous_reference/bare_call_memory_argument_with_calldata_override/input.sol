// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f(uint256[] memory a) public pure virtual returns (uint256) {
        return a.length;
    }
}

// A bare call is internal, so a memory argument doesn't convert to the
// override's calldata parameter, and only `A.f` applies.
contract B is A {
    function f(uint256[] calldata a) public pure override returns (uint256) {
        return a.length + 1;
    }

    function g(uint256[] memory a) public pure returns (uint256) {
        return f(a);
    }
}
