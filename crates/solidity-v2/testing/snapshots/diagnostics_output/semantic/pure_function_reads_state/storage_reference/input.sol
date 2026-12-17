// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads the state through a storage reference.
contract C {
    struct S {
        uint256 member;
    }

    function structMember(S storage s) internal pure returns (uint256) {
        return s.member;
    }

    function arrayElement(uint256[] storage items) internal pure returns (uint256) {
        return items[0];
    }

    function mappingElement(mapping(uint256 => uint256) storage map) internal pure returns (uint256) {
        return map[0];
    }

    function arrayLength(uint256[] storage items) internal pure returns (uint256) {
        return items.length;
    }

    function bytesLength(bytes storage data) internal pure returns (uint256) {
        return data.length;
    }
}
