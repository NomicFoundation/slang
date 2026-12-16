// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function modifies the state.
contract C {
    event E();

    uint256 x;
    uint256[] items;

    function assignment() public pure {
        x = 1;
    }

    // The array is read, and only its element is modified.
    function element() public pure {
        items[0] = 1;
    }

    function emission() public pure {
        emit E();
    }
}
