# IV1 Water — Water Hydrant

WorldWideView Rust data-source package for `arcgis.d7492ae41cfa.l0`.

ArcGIS FeatureServer layer 'Water Hydrant' from 'IV1_Water'. This is a feature layer containing the basic water infrastructure for the City of Grand Island, Nebraska. Includes pipes, hydrants, and valves.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d7492ae41cfa4287818e37e46f8d2ba0
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/IV1_Water/FeatureServer
- Layer: `Water Hydrant` (`esriGeometryPoint`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
