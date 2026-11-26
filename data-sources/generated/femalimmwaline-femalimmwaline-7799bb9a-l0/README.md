# FemaLimmwaLine: FemaLimmwaLine

WorldWideView Rust data-source package for `arcgis.7799bb9abdbe.l0`.

ArcGIS FeatureServer layer 'FemaLimmwaLine' from 'FemaLimmwaLine'. The FEMA Limmwa Line layer shows the approximate limit of moderate wave action during coastal flooding events as designated by FEMA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7799bb9abdbe4243be4032475c5c77cc
- Service: https://ags3.scgov.net/server/rest/services/Hosted/FemaLimmwaLine/FeatureServer
- Layer: `FemaLimmwaLine` (`esriGeometryPolyline`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
