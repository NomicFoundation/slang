// SPDX-License-Identifier: MIT
pragma solidity *;

// `selfdestruct` is deprecated from 0.8.18 (solc's warning 5159), with the
// wording explaining the EIP-6780 behavior change from 0.8.24. Earlier
// versions accept it silently.
contract C {
    function f(address payable beneficiary) public {
        selfdestruct(beneficiary);
    }
}
