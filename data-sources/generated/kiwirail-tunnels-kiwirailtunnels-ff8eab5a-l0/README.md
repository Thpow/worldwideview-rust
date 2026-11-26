# Kiwi Rail Tunnels

WorldWideView Rust data-source package for `arcgis.ff8eab5a0724.l0`.

ArcGIS FeatureServer layer 'KiwiRailTunnels' from 'KiwiRail Tunnels'. KiwiRail record of tunnels on the rail network of New Zealand

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff8eab5a0724475ca2c1ff4855050d59
- Service: https://services6.arcgis.com/eqX2HMCD3H8MUs6Q/arcgis/rest/services/KiwiRailTunnels/FeatureServer
- Layer: `KiwiRailTunnels` (`esriGeometryPolyline`)
- Owner: `gis.support@kiwirail.co.nz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
