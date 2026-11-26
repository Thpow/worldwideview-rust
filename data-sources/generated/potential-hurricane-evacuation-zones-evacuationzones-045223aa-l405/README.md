# Potential Hurricane Evacuation Zones

WorldWideView Rust data-source package for `arcgis.045223aab286.l405`.

ArcGIS FeatureServer layer 'EvacuationZones' from 'Potential Hurricane Evacuation Zones'. Polygon areas representing potential hurricane evacuation zones for emergency management and public safety planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=045223aab2864df79598b84aa5d4d60e
- Service: https://services3.arcgis.com/hSKL9bYjhP4rHxSD/arcgis/rest/services/Potential_Hurricane_Evacuation_Zones/FeatureServer
- Layer: `EvacuationZones` (`esriGeometryPolygon`)
- Owner: `tphillips_FCMAPS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
