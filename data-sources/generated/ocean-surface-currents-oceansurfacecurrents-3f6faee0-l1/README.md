# Ocean Surface Currents: OceanSurfaceCurrents

WorldWideView Rust data-source package for `arcgis.3f6faee01d2b.l1`.

ArcGIS FeatureServer layer 'OceanSurfaceCurrents' from 'Ocean Surface Currents'. The ocean's surface currents shape your local climate and ecosystem.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f6faee01d2b47c18694137091d3373b
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/OceanSurfaceCurrents/FeatureServer
- Layer: `OceanSurfaceCurrents` (`esriGeometryPolyline`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
