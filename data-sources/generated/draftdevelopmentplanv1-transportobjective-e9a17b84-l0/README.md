# Draft Development Plan V1 — Transport Objective

WorldWideView Rust data-source package for `arcgis.e9a17b84098d.l0`.

ArcGIS FeatureServer layer 'TransportObjective' from 'DraftDevelopmentPlanV1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9a17b84098d4ac994242fc70eda421f
- Service: https://services3.arcgis.com/vgpNvkwrqKit2cbA/arcgis/rest/services/DraftDevelopmentPlanV1/FeatureServer
- Layer: `TransportObjective` (`esriGeometryPolygon`)
- Owner: `WaterfordCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
