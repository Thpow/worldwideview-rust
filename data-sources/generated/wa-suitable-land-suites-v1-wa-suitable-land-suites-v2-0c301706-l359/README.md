# WA Suitable Land Suites

WorldWideView Rust data-source package for `arcgis.0c301706b1cd.l359`.

ArcGIS FeatureServer layer 'WA_Suitable_Land_Suites_V2' from 'WA_Suitable_Land_Suites_V1'. These parcels are suitable land for a wind farm due to their optimal wind speeds, proximity to existing electrical infrastructure, and minimal environmental and community impact.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c301706b1cd4b39866f3d3b173550f6
- Service: https://services-ap1.arcgis.com/s047i49VH0D2nqIM/arcgis/rest/services/WA_Suitable_Land_Suites_V1/FeatureServer
- Layer: `WA_Suitable_Land_Suites_V2` (`esriGeometryPolygon`)
- Owner: `mike@enhar.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
