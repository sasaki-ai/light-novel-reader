package com.lnreader.model.entity;

import lombok.Data;
import java.math.BigDecimal;
import java.time.OffsetDateTime;

@Data
public class Book {
    private Long id;
    private String title;
    private String titleReading;
    private String coverUrl;
    private String description;
    private String isbn;
    private String publisher;
    private String language;
    private Integer wordCount;
    private Integer chapterCount;
    private String status;
    private String metadata; // JSON string
    private BigDecimal averageRating;
    private Integer ratingCount;
    private Long viewCount;
    private OffsetDateTime createdAt;
    private OffsetDateTime updatedAt;
}
