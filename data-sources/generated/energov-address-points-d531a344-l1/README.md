# EnerGov — Address Points (laikevin)

WorldWideView Rust data-source package for `arcgis.d531a3448bb6.l1`.

ArcGIS FeatureServer layer 'Address Points' from 'EnerGov'. EnerGov Rest Service - Walton County GIS Data made for EnerGov application also general use for Walton County GIS data needs - Updated Weekly

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d531a3448bb6442b89b17e899d3561aa
- Service: https://services1.arcgis.com/TaXHPwWfIMuzJ7Ov/arcgis/rest/services/EnerGov/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `laikevin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
