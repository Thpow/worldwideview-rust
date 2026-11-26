# Flight Path Overlay District

WorldWideView Rust data-source package for `arcgis.3ed1334427a2.l0`.

ArcGIS FeatureServer layer 'Flight_Path_Overlay_District' from 'Flight Path Overlay District 06042020'. This overlay district is intended to protect the military flight paths from any encroachment that could prove hazardous to both aircraft using the flight paths and civilians within the flight path.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ed1334427a24ae5b58f380248984f5a
- Service: https://services.arcgis.com/p6AtkBQ0z2Evsivu/arcgis/rest/services/Flight_Path_Overlay_District/FeatureServer
- Layer: `Flight_Path_Overlay_District` (`esriGeometryPolygon`)
- Owner: `hherrmann_coj`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
