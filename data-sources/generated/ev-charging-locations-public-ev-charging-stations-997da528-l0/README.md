# EV Charging Locations Public — EV Charging Stations

WorldWideView Rust data-source package for `arcgis.997da528086d.l0`.

ArcGIS FeatureServer layer 'EV Charging Stations' from 'EV Charging Locations_Public'. point data for EV Charging Station Locations in the MPRB Regional Parks System.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=997da528086d4e00818a254e62329c3d
- Service: https://services6.arcgis.com/MU31z9HAakdc3W69/arcgis/rest/services/EV_Charging_Locations_Public/FeatureServer
- Layer: `EV Charging Stations` (`esriGeometryPoint`)
- Owner: `ayersjm0@minneapolisparks.org_minneapolisparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
