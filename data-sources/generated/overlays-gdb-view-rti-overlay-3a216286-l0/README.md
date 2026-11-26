# Overlays view — RTI Overlay

WorldWideView Rust data-source package for `arcgis.3a2162860455.l0`.

ArcGIS FeatureServer layer 'RTI_Overlay' from 'Overlays_gdb view'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a21628604554132a86072d8ba1995c1
- Service: https://services1.arcgis.com/OZXOaoaD8hmdOtqR/arcgis/rest/services/Overlays_gdb_view/FeatureServer
- Layer: `RTI_Overlay` (`esriGeometryPolygon`)
- Owner: `EMC_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
