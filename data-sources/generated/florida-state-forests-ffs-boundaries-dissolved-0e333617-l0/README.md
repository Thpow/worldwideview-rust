# Florida State Forests — FFS Boundaries Dissolved

WorldWideView Rust data-source package for `arcgis.0e333617c88d.l0`.

ArcGIS FeatureServer layer 'FFS_Boundaries_Dissolved' from 'Florida State Forests'. View layer of FFS State Forests, updated in May of 2026. This view layer is intended as a Public View and feeds all recreation maps and applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e333617c88d440f925736a1a0b90215
- Service: https://services3.arcgis.com/XYg2eF8UuxZVuVmF/arcgis/rest/services/Florida_State_Forests/FeatureServer
- Layer: `FFS_Boundaries_Dissolved` (`esriGeometryPolygon`)
- Owner: `allan.bostick_ffsfm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
