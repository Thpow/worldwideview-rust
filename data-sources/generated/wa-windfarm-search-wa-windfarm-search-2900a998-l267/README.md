# WA WindFarm Search

WorldWideView Rust data-source package for `arcgis.2900a998122a.l267`.

ArcGIS FeatureServer layer 'WA_WindFarm_Search' from 'WA_WindFarm_Search'. This ellipsoid polygon delineates the area where you can search for a wind farm.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2900a998122a4d80b5b9d55ce13d7f65
- Service: https://services-ap1.arcgis.com/s047i49VH0D2nqIM/arcgis/rest/services/WA_WindFarm_Search/FeatureServer
- Layer: `WA_WindFarm_Search` (`esriGeometryPolygon`)
- Owner: `mike@enhar.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
