# FTIG Layers — ACUB Area

WorldWideView Rust data-source package for `arcgis.9af74fe35251.l0`.

ArcGIS FeatureServer layer 'ACUB_Area' from 'FTIG Layers'. These layers are meant to support the federal grant application for the Kittatinny Ridge Sentinel Landscape.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9af74fe352514b49bcc7bb404d784140
- Service: https://services.arcgis.com/CPq7UDkBXVRqtgLR/arcgis/rest/services/FTIG_Layers/FeatureServer
- Layer: `ACUB_Area` (`esriGeometryPolygon`)
- Owner: `josvanbrak@PA.GOV_DCNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
