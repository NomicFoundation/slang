// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    string[8] defaultPalette;

    function getPalette() internal pure returns (string[8] memory p) {}

    // The storage branch is copied to memory, so both branches are
    // `string[8] memory`.
    function palette(bool set) public view returns (string[8] memory) {
        return set ? getPalette() : defaultPalette;
    }
}
