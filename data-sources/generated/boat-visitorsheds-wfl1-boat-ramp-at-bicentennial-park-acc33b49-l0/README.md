# Boat Visitorsheds — Boat Ramp at Bicentennial Park

WorldWideView Rust data-source package for `arcgis.acc33b49585e.l0`.

ArcGIS FeatureServer layer 'Boat Ramp at Bicentennial Park' from 'Boat Visitorsheds_WFL1'. web map of visitorsheds to select boat launches and marinas in the Narragansett Bay region based on 2019 cell phone data (Airsage)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=acc33b49585e4083b31fe76628e28134
- Service: https://services6.arcgis.com/aknZhNpfQunD2p0u/arcgis/rest/services/Boat_Visitorsheds_WFL1/FeatureServer
- Layer: `Boat Ramp at Bicentennial Park` (`esriGeometryPoint`)
- Owner: `NBEP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
