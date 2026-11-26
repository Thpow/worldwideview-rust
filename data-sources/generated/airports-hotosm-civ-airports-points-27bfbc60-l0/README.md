# Airports — hotosm civ airports points

WorldWideView Rust data-source package for `arcgis.27bfbc6004a7.l0`.

ArcGIS FeatureServer layer 'hotosm_civ_airports_points' from 'Airports'. HOTOSM Côte d'Ivoire Airports (OpenStreetMap Export) OpenStreetMap exports for use in GIS applications. Downloaded from HDX on 05/07/2021 This theme includes all OpenStreetMap features in this area matching: aeroway IS NOT NULL OR building = 'aerodrome' OR emergency:helipad IS NOT NULL OR emergency = 'landing_site' Features may have these attribute

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27bfbc6004a74d2bb048b012b23c02bb
- Service: https://services6.arcgis.com/C0HVLQJI37vYnazu/arcgis/rest/services/Airports/FeatureServer
- Layer: `hotosm_civ_airports_points` (`esriGeometryPoint`)
- Owner: `sven.schmitz-leuffen_uneplive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
