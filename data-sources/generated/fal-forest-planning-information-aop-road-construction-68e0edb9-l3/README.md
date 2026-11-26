# FAL - Forest Planning Information — AOP - Road Construction

WorldWideView Rust data-source package for `arcgis.68e0edb94d3b.l3`.

ArcGIS FeatureServer layer 'AOP - Road Construction' from 'FAL - Forest Planning Information'. This service contains Forest Planning data as administered by Forest Ecosystem Management Division, Department of Forestry, Agriculture and Lands. The dataset incudes planning data for Newfoundland, presenting the most current information available, updated regularly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=68e0edb94d3b4f2ab892e9ac4f2f14d4
- Service: https://services8.arcgis.com/aCyQID5qQcyrJMm2/arcgis/rest/services/FFA_ForestPlanning/FeatureServer
- Layer: `AOP - Road Construction` (`esriGeometryPolyline`)
- Owner: `AdrianRicketts@gov.nl.ca_GNL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
