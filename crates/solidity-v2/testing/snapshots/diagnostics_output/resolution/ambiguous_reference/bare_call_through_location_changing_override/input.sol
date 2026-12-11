// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract I {
    function h(uint256[] calldata xs) public pure virtual returns (uint256);
}

// Before 0.8.14 an override may change a parameter's data location, and it
// still replaces the base declaration, so the call has a single candidate.
contract C is I {
    function h(uint256[] memory xs) public pure override returns (uint256) {
        return xs.length;
    }

    function g(uint256[] memory xs) public pure returns (uint256) {
        return h(xs);
    }
}
