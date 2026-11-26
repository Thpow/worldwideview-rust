# Town Corners

WorldWideView Rust data-source package for `arcgis.615c4e756552.l0`.

ArcGIS FeatureServer layer 'Town Corners' from 'Town Corners'. An interactive GIS map displaying the approximate locations of city and town corners and record data for research and plotting purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=615c4e7565524d7d9dd781cfaee4b52e
- Service: https://gis.massdot.state.ma.us/arcgis/rest/services/Boundaries/TownCorners/FeatureServer
- Layer: `Town Corners` (`esriGeometryPoint`)
- Owner: `massDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
