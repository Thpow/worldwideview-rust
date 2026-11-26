# State Land - All — State Land - Line

WorldWideView Rust data-source package for `arcgis.6d07486cc579.l0`.

ArcGIS FeatureServer layer 'State Land - Line' from 'State Land - All'. This data set was developed to provide the general public with easy access to land records information as it appears on the State status plats.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d07486cc5794308917dfbd72ce8cb5f
- Service: https://arcgis.dnr.alaska.gov/arcgis/rest/services/OpenData/Ownership_StateLandAll/FeatureServer
- Layer: `State Land - Line` (`esriGeometryPolyline`)
- Owner: `irm_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
