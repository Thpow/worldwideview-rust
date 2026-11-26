# Road Closures (1777de)

WorldWideView Rust data-source package for `arcgis.671ec3281ceb.l0`.

ArcGIS FeatureServer layer 'Road Closures' from 'evacuation_zones_0731_1000'. Colockum Tarps Fire status map to show current fire perimeter, road closures, and evacuation boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=671ec3281ceb45029715cbd6353ef878
- Service: https://services.arcgis.com/eSnyVpqwqWBADfzp/arcgis/rest/services/evacuation_zones_0731_1000/FeatureServer
- Layer: `Road Closures` (`esriGeometryPoint`)
- Owner: `KitCoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
