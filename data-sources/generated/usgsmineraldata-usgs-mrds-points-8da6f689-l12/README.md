# USGS Mineral Data — USGS MRDS Points

WorldWideView Rust data-source package for `arcgis.8da6f6896dc7.l12`.

ArcGIS FeatureServer layer 'USGS MRDS Points' from 'USGSMineralData'. Clipped copy of the USGS mineral deposit and MRDS data sets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8da6f6896dc741e58465fc83eb41b9df
- Service: https://services.arcgis.com/CXYUMoYknZtf5Qr3/arcgis/rest/services/USGSMineralData/FeatureServer
- Layer: `USGS MRDS Points` (`esriGeometryPoint`)
- Owner: `lmpatterson_NDOM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
