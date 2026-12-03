// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    event dup();
    function dup() public {}

    // The qualifier is declared twice, which is reported at the declarations.
    dup.S s;
}
