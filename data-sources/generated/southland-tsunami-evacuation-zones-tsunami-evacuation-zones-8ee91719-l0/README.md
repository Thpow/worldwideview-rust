# Southland Tsunami Evacuation Zones

WorldWideView Rust data-source package for `arcgis.8ee91719b4bc.l0`.

ArcGIS FeatureServer layer 'Tsunami Evacuation Zones' from 'Southland Tsunami Evacuation Zones'. This dataset shows an indication of populated areas along the Southland coastline that should be evacuated in a tsunami.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ee91719b4bc4c8a911bf214a4f8450d
- Service: https://services-ap1.arcgis.com/Op8HoTOrEUMvzOXC/arcgis/rest/services/Tsunami_Evacuation_Zones/FeatureServer
- Layer: `Tsunami Evacuation Zones` (`esriGeometryPolygon`)
- Owner: `EMSouthland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
