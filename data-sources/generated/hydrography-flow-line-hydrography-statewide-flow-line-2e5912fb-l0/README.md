# Hydrography Flow Line — Hydrography Statewide Flow Line

WorldWideView Rust data-source package for `arcgis.2e5912fb5eee.l0`.

ArcGIS FeatureServer layer 'Hydrography_Statewide_Flow_Line' from 'Hydrography_Flow_Line'. The Statewide Flow Line data was developed as mandated in the Oregon Private Forest Accord (PFA), a result of negotiations between timber industry and conservationists to better protect fish habitat through increased requirements in the Oregon Forest Pracitces Act (FPA) on tree retention in riparian habitats along fish bearing streams. The Flow Lin

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e5912fb5eee426aa927a17acfee7b4a
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Hydrography_Flow_Line/FeatureServer
- Layer: `Hydrography_Statewide_Flow_Line` (`esriGeometryPolyline`)
- Owner: `Oregon_ODF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
