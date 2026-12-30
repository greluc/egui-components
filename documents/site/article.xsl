<?xml version="1.0" encoding="utf-8"?>
<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
                xmlns:d="http://docbook.org/ns/docbook" exclude-result-prefixes="d">
  <xsl:output method="xml" omit-xml-declaration="yes" encoding="utf-8"/>
  <xsl:strip-space elements="*"/>

  <xsl:template match="d:article">
    <html lang="{@xml:lang}" data-print="dark">
      <head>
        <meta charset="utf-8"/>
        <meta name="viewport" content="width=device-width, initial-scale=1"/>
        <title><xsl:value-of select="d:info/d:title"/> · greluc</title>
        <link rel="stylesheet" href="../../web/tokens.css"/>
        <link rel="stylesheet" href="../../web/flieder.css"/>
        <link rel="stylesheet" href="layout.css"/>
        <link rel="stylesheet" href="publication.css"/>
        <link rel="stylesheet" href="article.css"/>
        <script defer="defer" src="../../web/input.js"><xsl:text> </xsl:text></script>
        <script defer="defer" src="publication.js"><xsl:text> </xsl:text></script>
      </head>
      <body class="flieder" id="start">
        <a class="skip" href="#content">Skip to text</a>
        <header>
          <div class="wrap bar">
            <strong><xsl:value-of select="d:info/d:author/d:orgname"/></strong>
            <label>Print layout
              <select id="paper">
                <option value="portrait">A4 portrait</option>
                <option value="landscape">A4 landscape</option>
              </select>
            </label>
            <label hidden="hidden">Appearance
              <select id="mode">
                <option value="system">System</option>
                <option value="dark">Dark</option>
                <option value="light">Light</option>
                <option value="dark-contrast">Dark high contrast</option>
                <option value="light-contrast">Light high contrast</option>
              </select>
            </label>
          </div>
          <div class="cover">
            <div class="wrap">
              <p><xsl:value-of select="d:info/d:bibliomisc[@role='family']"/></p>
              <h1><xsl:value-of select="d:info/d:title"/></h1>
              <p><xsl:value-of select="d:info/d:edition"/> · <xsl:value-of select="d:info/d:date"/></p>
            </div>
          </div>
        </header>
        <div class="wrap page">
          <nav aria-label="On this page">
            <strong class="contents-title">On this page</strong>
            <ul><xsl:apply-templates select="d:section" mode="contents"/></ul>
          </nav>
          <main id="content" tabindex="-1">
            <p class="lead"><xsl:value-of select="d:info/d:abstract/d:para"/></p>
            <xsl:apply-templates select="d:section"/>
          </main>
        </div>
        <footer class="wrap actions">
          <a href="#start">Back to top</a>
          <button type="button" id="print" hidden="hidden">Print</button>
        </footer>
      </body>
    </html>
  </xsl:template>

  <xsl:template match="d:section" mode="contents">
    <li>
      <a href="#{@xml:id}"><xsl:value-of select="d:title"/></a>
      <xsl:if test="d:section">
        <ul><xsl:apply-templates select="d:section" mode="contents"/></ul>
      </xsl:if>
    </li>
  </xsl:template>

  <xsl:template match="d:section">
    <section>
      <xsl:variable name="level" select="count(ancestor::d:section) + 2"/>
      <xsl:choose>
        <xsl:when test="$level &lt;= 6">
          <xsl:element name="h{$level}">
            <xsl:attribute name="id"><xsl:value-of select="@xml:id"/></xsl:attribute>
            <xsl:attribute name="tabindex">-1</xsl:attribute>
            <xsl:value-of select="d:title"/>
          </xsl:element>
        </xsl:when>
        <xsl:otherwise>
          <div id="{@xml:id}" tabindex="-1" role="heading" aria-level="{$level}"><xsl:value-of select="d:title"/></div>
        </xsl:otherwise>
      </xsl:choose>
      <xsl:apply-templates select="*[not(self::d:title)]"/>
    </section>
  </xsl:template>

  <xsl:template match="d:para"><p><xsl:apply-templates/></p></xsl:template>
  <xsl:template match="d:procedure"><ol><xsl:apply-templates/></ol></xsl:template>
  <xsl:template match="d:step"><li><xsl:apply-templates/></li></xsl:template>
  <xsl:template match="d:informaltable">
    <table class="article-table" aria-labelledby="{../@xml:id}"><xsl:apply-templates/></table>
  </xsl:template>
  <xsl:template match="d:thead | d:tbody | d:tr | d:th | d:td">
    <xsl:element name="{local-name()}">
      <xsl:copy-of select="@scope"/>
      <xsl:if test="@align='right'"><xsl:attribute name="class">numeric</xsl:attribute></xsl:if>
      <xsl:apply-templates/>
    </xsl:element>
  </xsl:template>
</xsl:stylesheet>
