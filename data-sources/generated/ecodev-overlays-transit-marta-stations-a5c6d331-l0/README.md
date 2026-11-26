# EcoDev overlays — transit marta stations

WorldWideView Rust data-source package for `arcgis.a5c6d331ccec.l0`.

ArcGIS FeatureServer layer 'transit_marta_stations' from 'EcoDev_overlays'. Economic Development Overlays

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5c6d331ccec4b669f004e1a1c6e03da
- Service: https://services7.arcgis.com/CPLm4MuWYjfnA2R9/arcgis/rest/services/EcoDev_overlays/FeatureServer
- Layer: `transit_marta_stations` (`esriGeometryPoint`)
- Owner: `tmorgan_eastpointgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
