# FEMA Flood Data — Base Flood Elevations - BFE

WorldWideView Rust data-source package for `arcgis.d0d3c61fc4a3.l0`.

ArcGIS FeatureServer layer 'Base Flood Elevations - BFE' from 'FEMA Flood Data'. Data is from FEMA and is the most up to date we have on flood data. Contact FEMA for any questions relating to the data as we do not maintain this.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0d3c61fc4a3484697c9866b71e0ebad
- Service: https://services1.arcgis.com/Ur3TPhgM56qvxaar/arcgis/rest/services/FEMA_Flood_Data/FeatureServer
- Layer: `Base Flood Elevations - BFE` (`esriGeometryPolyline`)
- Owner: `SKjeffcomo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
