# Aids to Navigation (marinecadastre noaa)

WorldWideView Rust data-source package for `arcgis.3b44085a6472.l0`.

ArcGIS FeatureServer layer 'Aids to Navigation' from 'Aids to Navigation'. Aids to navigation (ATONs) help mariners navigate by showing safe routes, warning of dangers, or marking specific locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b44085a647241509d2f9a9a370c2722
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/AtoNs/FeatureServer
- Layer: `Aids to Navigation` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
