# Country Club South — CountryClub

WorldWideView Rust data-source package for `arcgis.b3d6f3cd90bf.l0`.

ArcGIS FeatureServer layer 'CountryClub' from 'Country Club South'. A tornado that occurred on October 06, 2010 near the Country Club Subdivision in Flagstaff.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3d6f3cd90bf4caf95eaeacd6f6e7e5a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/CountryClub/FeatureServer
- Layer: `CountryClub` (`esriGeometryPoint`)
- Owner: `NWS.FGZ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
