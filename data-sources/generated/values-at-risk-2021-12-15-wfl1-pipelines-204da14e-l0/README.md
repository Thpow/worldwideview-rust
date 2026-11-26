# Pipelines (eoc em sbcoem)

WorldWideView Rust data-source package for `arcgis.204da14ed9fd.l0`.

ArcGIS FeatureServer layer 'Pipelines' from 'Values At Risk 2021_12_15_WFL1'. Alisal Fire BAER WERT Values At Risk

- ArcGIS item: https://www.arcgis.com/home/item.html?id=204da14ed9fd48339c4f807f6f5100dd
- Service: https://services9.arcgis.com/ztLwtMXzJMy86yJE/arcgis/rest/services/Values_At_Risk_2021_12_15_WFL1/FeatureServer
- Layer: `Pipelines` (`esriGeometryPolyline`)
- Owner: `eoc_em_sbcoem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
