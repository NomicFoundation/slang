// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function writes state variables.
contract Base {
    uint256 internal inherited;
}

contract C is Base {
    uint256 x;
    uint256 y;

    function assignment() public view {
        x = 1;
    }

    function qualified() public view {
        Base.inherited = 1;
    }

    function compoundAssignment() public view {
        x += 1;
    }

    function increments() public view {
        x++;
        --x;
    }

    function deletion() public view {
        delete x;
    }

    function components(uint256 z) public view {
        (x, z, (y)) = (1, 2, 3);
    }
}
