# msvc Neighborhood MPD CA — MPD Neighborhoods CASU

WorldWideView Rust data-source package for `arcgis.fc9f09591fbd.l0`.

ArcGIS FeatureServer layer 'MPD_NeighborhoodsCASU' from 'msvcNeighborhood_MPD_CA'. Neighborhood service to be used for the MPD Crime Alert email sign up lists.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc9f09591fbd422d9ccfe95eca58ff86
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/msvcNeighborhood_MPD_CA/FeatureServer
- Layer: `MPD_NeighborhoodsCASU` (`esriGeometryPolygon`)
- Owner: `Mark.Benishek@minneapolismn.gov_cityoflakes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
