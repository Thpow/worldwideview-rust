# Vessel Routing Measures

WorldWideView Rust data-source package for `arcgis.c609b171d320.l0`.

ArcGIS FeatureServer layer 'Vessel Routing Measures' from 'Vessel Routing Measures'. Vessel routing measures designate traffic lanes, as well as precautionary and other geographic features, for the primary purpose of navigation over all other uses. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c609b171d3204e2eb9dbac60feb0f9f6
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/VesselRoutingMeasures/FeatureServer
- Layer: `Vessel Routing Measures` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
