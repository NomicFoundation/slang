// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads state variables.
contract Base {
    uint256 internal inherited;
}

contract C is Base {
    uint256 x;

    function plain() public pure returns (uint256) {
        return x;
    }

    function qualified() public pure returns (uint256) {
        return Base.inherited;
    }
}
