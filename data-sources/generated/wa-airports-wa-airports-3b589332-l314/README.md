# WA Airports

WorldWideView Rust data-source package for `arcgis.3b589332fa42.l314`.

ArcGIS FeatureServer layer 'WA_Airports' from 'WA_Airports'. The location of the airports is a critical factor in various analyses, including the planning and development of infrastructure projects such as wind farms. Understanding the precise location of airports helps in ensuring that any new developments comply with aviation safety regulations and do not interfere with air traffic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b589332fa424b0bbe991f993b50a680
- Service: https://services-ap1.arcgis.com/s047i49VH0D2nqIM/arcgis/rest/services/WA_Airports/FeatureServer
- Layer: `WA_Airports` (`esriGeometryPoint`)
- Owner: `mike@enhar.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
