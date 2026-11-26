# public_features_v2 public view AlertSanDiego: Localized Hazards

WorldWideView Rust data-source package for `arcgis.521e82fb258e.l0`.

ArcGIS FeatureServer layer 'Localized Hazards' from 'public_features_v2 public view AlertSanDiego'. Public feed of emergency public information from the County of San Diego Office of Emergency Services (OES). Fire, evacuation, and other hazard boundaries are approximate and can change rapidly. This map is based on official mapping sources that show rough footprints of active emergencies and emergency notification areas from responding agencies th

- ArcGIS item: https://www.arcgis.com/home/item.html?id=521e82fb258e4108bc3ef3fd244e0e5c
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/public_features_v2_public_view_AlertSanDiego/FeatureServer
- Layer: `Localized Hazards` (`esriGeometryPoint`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
