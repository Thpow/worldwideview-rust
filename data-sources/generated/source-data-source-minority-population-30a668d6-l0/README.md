# Source Data — Source Minority Population

WorldWideView Rust data-source package for `arcgis.30a668d622bf.l0`.

ArcGIS FeatureServer layer 'Source_Minority_Population' from 'Source Data'. Source data for SPC Broadband Connectivity Index

- ArcGIS item: https://www.arcgis.com/home/item.html?id=30a668d622bf445c850740a703493a4b
- Service: https://services3.arcgis.com/MV5wh5WkCMqlwISp/arcgis/rest/services/Source_Data/FeatureServer
- Layer: `Source_Minority_Population` (`esriGeometryPolygon`)
- Owner: `spcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
