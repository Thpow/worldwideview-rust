# FWCLT Suitability Variables — Streetlight Score

WorldWideView Rust data-source package for `arcgis.2efb05aa7003.l66`.

ArcGIS FeatureServer layer 'Streetlight Score' from 'FWCLT Suitability Variables'. The transformed (reclassified/scored) variables that went into the Fort Worth Community Land Trust's suitability composite.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2efb05aa70034737b0cc5f2f664bc0d7
- Service: https://services3.arcgis.com/ScA13jbQsJFGdGdr/arcgis/rest/services/FWCLT_Suitability_Variables/FeatureServer
- Layer: `Streetlight Score` (`esriGeometryPolygon`)
- Owner: `rsingh_devstratonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
