# Health Facilities — hotosm civ health facilities points

WorldWideView Rust data-source package for `arcgis.b21f60e8f45e.l0`.

ArcGIS FeatureServer layer 'hotosm_civ_health_facilities_points' from 'Health Facilities'. HOTOSM Côte d'Ivoire Health Facilities (OpenStreetMap Export) OpenStreetMap exports for use in GIS applications. Downloaded from HDX on 05/07/2021 This theme includes all OpenStreetMap features in this area matching: healthcare IS NOT NULL OR amenity IN ('doctors','dentist','clinic','hospital','pharmacy') Features may have these attributes: source 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b21f60e8f45e4fb5aff430df1bf13f02
- Service: https://services6.arcgis.com/C0HVLQJI37vYnazu/arcgis/rest/services/Health_Facilities/FeatureServer
- Layer: `hotosm_civ_health_facilities_points` (`esriGeometryPoint`)
- Owner: `sven.schmitz-leuffen_uneplive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
