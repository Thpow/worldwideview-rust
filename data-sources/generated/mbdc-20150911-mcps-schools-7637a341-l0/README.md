# MCPS Schools

WorldWideView Rust data-source package for `arcgis.7637a341cd24.l0`.

ArcGIS FeatureServer layer 'MCPS_Schools' from 'MBDC_20150911'. Montgomery County Median Income by 2010 Census Tract (ACS 2013-2009 5-yr estimate)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7637a341cd24482eadec3432f3fc3b59
- Service: https://services1.arcgis.com/HbzrdBZjOwNHp70P/arcgis/rest/services/MBDC_20150911/FeatureServer
- Layer: `MCPS_Schools` (`esriGeometryPoint`)
- Owner: `nicholas.holdzkom`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
