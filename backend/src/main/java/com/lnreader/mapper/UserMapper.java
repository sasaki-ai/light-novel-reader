package com.lnreader.mapper;

import com.lnreader.model.entity.User;
import org.apache.ibatis.annotations.Mapper;
import org.apache.ibatis.annotations.Param;

import java.time.OffsetDateTime;

@Mapper
public interface UserMapper {
    User findById(Long id);
    User findByUsername(String username);
    User findByEmail(String email);
    int insert(User user);

    int insertRefreshToken(@Param("userId") Long userId,
                           @Param("tokenHash") String tokenHash,
                           @Param("expiresAt") OffsetDateTime expiresAt);
    String findRefreshToken(@Param("userId") Long userId,
                            @Param("tokenHash") String tokenHash);
    int revokeRefreshToken(@Param("userId") Long userId,
                           @Param("tokenHash") String tokenHash);
    int revokeAllRefreshTokens(String tokenHash);
}
