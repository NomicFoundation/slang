// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    event E();
    function E() public {}

    // The name is declared twice, which is reported at the declarations.
    function f() public {
        emit E();
    }
}
