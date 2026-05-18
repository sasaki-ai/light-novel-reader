package com.lnreader.security;

public record UserPrincipal(Long userId, String username, String role) {
}
