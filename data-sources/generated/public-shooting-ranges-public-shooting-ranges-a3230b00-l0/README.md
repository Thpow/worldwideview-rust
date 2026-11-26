# Public Shooting Ranges

WorldWideView Rust data-source package for `arcgis.a3230b005633.l0`.

ArcGIS FeatureServer layer 'Public Shooting Ranges' from 'Public Shooting Ranges'. This layer contains point data representing the locations of public shooting ranges within West Virginia. It includes information on the name, location, ownership, management, available facilities, allowed activities, and operating hours of each shooting range.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3230b0056334e6794208bd1c94c7978
- Service: https://services9.arcgis.com/SQbkdxLkuQJuLGtx/arcgis/rest/services/Public_Shooting_Ranges_view/FeatureServer
- Layer: `Public Shooting Ranges` (`esriGeometryPoint`)
- Owner: `bbachman_WVDNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
