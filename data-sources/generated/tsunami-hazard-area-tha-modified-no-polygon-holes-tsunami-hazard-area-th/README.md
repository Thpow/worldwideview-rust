# Tsunami Hazard Area (THA) MODIFIED_NO POLYGON HOLES: Tsunami_Hazard_Area_(THA)_MODIFIED_NO_POLYGON_HOLES

WorldWideView Rust data-source package for `arcgis.8322cec42a75.l0`.

ArcGIS FeatureServer layer 'Tsunami_Hazard_Area_(THA)_MODIFIED_NO_POLYGON_HOLES' from 'Tsunami Hazard Area (THA) MODIFIED_NO POLYGON HOLES'. This is a County OES modified version of the Tsunami Hazard Area produced by the State of California and AECOM in 2022. This version only covers San Diego County coastal areas and eliminates polygon holes to ensure that it will import properly into the OES Emergency Map in Mapbox. This layer is only intended for use in the OES EOC Story Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8322cec42a754a37816a87bb998aa240
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/Tsunami_Hazard_Area_(THA)_MODIFIED_NO_POLYGON_HOLES/FeatureServer
- Layer: `Tsunami_Hazard_Area_(THA)_MODIFIED_NO_POLYGON_HOLES` (`esriGeometryPolygon`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
