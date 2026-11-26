# USDM 20020108 M

WorldWideView Rust data-source package for `arcgis.99fbc8e03b83.l0`.

ArcGIS FeatureServer layer 'USDM_20020108_M' from 'USDM_20020108_M'. U.S. Drought monitor map for a peak drought event in Maine.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99fbc8e03b8342729d48f7946d428c6f
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/USDM_20020108_M/FeatureServer
- Layer: `USDM_20020108_M` (`esriGeometryPolygon`)
- Owner: `Paul.Styslinger@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
