# Historical Tsunami Marigrams — Historical Marigrams

WorldWideView Rust data-source package for `arcgis.77b2d9506235.l0`.

ArcGIS FeatureServer layer 'Historical Marigrams' from 'Historical Tsunami Marigrams'. Locations of historical tsunami marigrams (tide gauge records) archived at NOAA NCEI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77b2d95062354c84936b9136c067cdf3
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Historical_Marigrams/FeatureServer
- Layer: `Historical Marigrams` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
