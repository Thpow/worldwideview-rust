# Tornado Heavy Damage Areas

WorldWideView Rust data-source package for `arcgis.b7c632142a57.l0`.

ArcGIS FeatureServer layer 'TornadoHeavyDamageAreas' from 'TornadoHeavyDamageAreas'. Areas of heavy damage from the December 11, 2021 tornado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7c632142a574444a5947243303a9e6a
- Service: https://services5.arcgis.com/o6ioDArHE4is3oSE/arcgis/rest/services/TornadoHeavyDamageAreas/FeatureServer
- Layer: `TornadoHeavyDamageAreas` (`esriGeometryPolygon`)
- Owner: `quentin.walker@ky.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
