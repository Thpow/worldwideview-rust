# ACLED USA 2020

WorldWideView Rust data-source package for `arcgis.40f1de9aa12f.l0`.

ArcGIS FeatureServer layer 'ACLED_USA_2020' from 'ACLED_USA_2020'. Data on protests and demonstrations in the United States from May 24 to September 26, 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=40f1de9aa12f4f349c3fc1a458ff0327
- Service: https://services3.arcgis.com/iuNbZYJOrAYBrPyC/arcgis/rest/services/ACLED_USA_2020/FeatureServer
- Layer: `ACLED_USA_2020` (`esriGeometryPoint`)
- Owner: `ltravi01_TuftsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
