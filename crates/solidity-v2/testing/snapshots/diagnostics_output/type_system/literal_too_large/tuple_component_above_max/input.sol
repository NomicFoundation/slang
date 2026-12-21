// SPDX-License-Identifier: MIT
pragma solidity *;

// Among other components, a number literal needs a type of its own, and no
// unsigned integer type holds `2**256`.

contract C {
    function f() public pure returns (uint256, uint256) {
        return (1, 2**256);
    }
}
