# Intermodal Facilities

WorldWideView Rust data-source package for `arcgis.953c9bf23842.l2`.

ArcGIS FeatureServer layer 'IntermodalFacilities' from 'Intermodal_Facilities'. Facilities that enable two or more forms of transportation. For example, shipping port that loads onto trains.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=953c9bf238424ffb82172fa3e4fc02e1
- Service: https://services.arcgis.com/Aur8tCo478N3VovT/arcgis/rest/services/Intermodal_Facilities/FeatureServer
- Layer: `IntermodalFacilities` (`esriGeometryPoint`)
- Owner: `NJDCA.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
