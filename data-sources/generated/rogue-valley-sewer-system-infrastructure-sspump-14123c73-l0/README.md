# Rogue Valley Sewer System Infrastructure — ssPump

WorldWideView Rust data-source package for `arcgis.14123c73cce8.l0`.

ArcGIS FeatureServer layer 'ssPump' from 'Rogue Valley Sewer System Infrastructure'. Comprehensive spatial data for Rogue Valley's sanitary sewer system including pump stations, manholes, pressurized and gravity mains, supporting infrastructure management and planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14123c73cce846188079b85a46742aa7
- Service: https://services5.arcgis.com/f9aJvXZvmLstTQ3E/arcgis/rest/services/RVSS_US_sewerlinemap/FeatureServer
- Layer: `ssPump` (`esriGeometryPoint`)
- Owner: `dforbuss_RVSS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
