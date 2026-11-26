# Ocean Surface Currents (carinem)

WorldWideView Rust data-source package for `arcgis.e342d29f83f6.l1`.

ArcGIS FeatureServer layer 'OceanSurfaceCurrents' from 'Ocean Surface Currents'. The ocean's surface currents shape your local climate and ecosystem.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e342d29f83f648859e890fc33bb144cd
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/OceanSurfaceCurrents/FeatureServer
- Layer: `OceanSurfaceCurrents` (`esriGeometryPolyline`)
- Owner: `carinem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
