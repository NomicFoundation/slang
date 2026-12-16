// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function sends value.
contract C {
    function transfer(address payable a) public view {
        a.transfer(1);
    }

    function send(address payable a) public view returns (bool) {
        return a.send(1);
    }
}
