# Hailstorms in the U.S. — Hailstorms C

WorldWideView Rust data-source package for `arcgis.5972242f4471.l0`.

ArcGIS FeatureServer layer 'Hailstorms_C' from 'Hailstorms in the U.S.'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays hailstorms in the United States between 1955 and 2025. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5972242f44714758b97c415a62a49ad5
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Hailstorms_in_the_US_View/FeatureServer
- Layer: `Hailstorms_C` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
