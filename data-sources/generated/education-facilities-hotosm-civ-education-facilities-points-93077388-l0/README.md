# Education Facilities — hotosm civ education facilities points

WorldWideView Rust data-source package for `arcgis.93077388b529.l0`.

ArcGIS FeatureServer layer 'hotosm_civ_education_facilities_points' from 'Education Facilities'. HOTOSM Côte d'Ivoire Education Facilities (OpenStreetMap Export) OpenStreetMap exports for use in GIS applications. Downloaded from HDX on 05/07/2021 This theme includes all OpenStreetMap features in this area matching: amenity IN ('kindergarten','school','college','university') OR building IN ('kindergarten','school','college','university') Featur

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93077388b5294875848f9c3f57f8380a
- Service: https://services6.arcgis.com/C0HVLQJI37vYnazu/arcgis/rest/services/Education_Facilities/FeatureServer
- Layer: `hotosm_civ_education_facilities_points` (`esriGeometryPoint`)
- Owner: `sven.schmitz-leuffen_uneplive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
