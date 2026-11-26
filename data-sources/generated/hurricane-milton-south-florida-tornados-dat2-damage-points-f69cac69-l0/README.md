# Hurricane Milton South Florida Tornados DAT2 — Damage Points

WorldWideView Rust data-source package for `arcgis.f69cac690540.l0`.

ArcGIS FeatureServer layer 'Damage Points' from 'Hurricane Milton South Florida Tornados DAT2'. Map that includes damage points, damage paths, and damage polygons from a tornado outbreak that occurred across South Florida on October 9th, 2024, associated with Hurricane Milton.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f69cac69054046b6b0f22605ef8cb1da
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/updatedDAT/FeatureServer
- Layer: `Damage Points` (`esriGeometryPoint`)
- Owner: `NWS.MFL_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
