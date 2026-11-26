# FAL - Wildfire: Wildfire

WorldWideView Rust data-source package for `arcgis.a49c85097a60.l1`.

ArcGIS FeatureServer layer 'Wildfire' from 'FAL - Wildfire'. This service contains fire data as administered by Forest Engineering and Industry Services, Department of Forestry, Agriculture and Lands. The information present within this dataset represents the most current information available at this time.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a49c85097a604b99b5766e1fd7f8919d
- Service: https://services8.arcgis.com/aCyQID5qQcyrJMm2/arcgis/rest/services/FFA_Wildfire/FeatureServer
- Layer: `Wildfire` (`esriGeometryPoint`)
- Owner: `AdrianRicketts@gov.nl.ca_GNL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
