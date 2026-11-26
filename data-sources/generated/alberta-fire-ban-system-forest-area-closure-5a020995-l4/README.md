# Alberta Fire Ban System — Forest Area Closure

WorldWideView Rust data-source package for `arcgis.5a0209956cae.l4`.

ArcGIS FeatureServer layer 'Forest Area Closure' from 'Alberta Fire Ban System'. Alberta Fire Ban System Service to provide a representation of all Fire Control Orders which include the Forest Area Closures, Fire Bans, Fire Restrictions and the Fire Advisories for the province of Alberta. The Off Highway Vehicle (OHV) Restrictions for the province of Alberta are included in a separate service. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a0209956cae4ce4b90106ee4b49bdd4
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/alberta_fire_ban_system/FeatureServer
- Layer: `Forest Area Closure` (`esriGeometryPolygon`)
- Owner: `WMBappServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
