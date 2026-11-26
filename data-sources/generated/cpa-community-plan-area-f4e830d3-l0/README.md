# CPA — Community Plan Area

WorldWideView Rust data-source package for `arcgis.f4e830d3882d.l0`.

ArcGIS FeatureServer layer 'Community Plan Area' from 'CPA'. Community Plan Areas (CPA) are subdivisions of the City of Los Angeles for the purpose of promoting sound planning practices and fostering a reasonable mix of land uses. There are thirty-four (34) Community Plan Areas. Community Plan Areas were defined by City ordinance in the early 1960s and the naming convention is generally designated by hyphena

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4e830d3882d457bb9d9241cdff0b10a
- Service: https://services5.arcgis.com/7nsPwEMP38bSkCjy/arcgis/rest/services/CPA/FeatureServer
- Layer: `Community Plan Area` (`esriGeometryPolygon`)
- Owner: `GIS@LADCP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
