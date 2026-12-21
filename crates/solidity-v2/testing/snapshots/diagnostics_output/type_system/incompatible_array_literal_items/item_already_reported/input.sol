// SPDX-License-Identifier: MIT
pragma solidity *;

// The literal cannot be an item on its own, which is the only problem
// reported. The array is not judged again for its items having no common type.

contract C {
    function f() public pure returns (bool[2] memory) {
        return [true, 2**256];
    }
}
