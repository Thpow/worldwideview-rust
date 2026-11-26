# Military Airport Zones — MAZ

WorldWideView Rust data-source package for `arcgis.8ccfd2420fdd.l0`.

ArcGIS FeatureServer layer 'MAZ' from 'MilitaryAirportZones'. Military Airport Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ccfd2420fdd485aa917b2a7a1c2edac
- Service: https://services2.arcgis.com/xEhz4K4uxbjGXOPE/arcgis/rest/services/MilitaryAirportZones/FeatureServer
- Layer: `MAZ` (`esriGeometryPolygon`)
- Owner: `cfitzgerald_HCBCC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
