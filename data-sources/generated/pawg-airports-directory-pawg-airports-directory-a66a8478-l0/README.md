# PAWG Airports Directory

WorldWideView Rust data-source package for `arcgis.a66a847869c1.l0`.

ArcGIS FeatureServer layer 'PAWG_Airports_Directory' from 'PAWG Airports Directory'. PA airports and characterization for CAP use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a66a847869c14429b65649f8f5887372
- Service: https://services9.arcgis.com/U0vgiXgwLpyQDfbW/arcgis/rest/services/PAWG_Airports_Directory/FeatureServer
- Layer: `PAWG_Airports_Directory` (`esriGeometryPoint`)
- Owner: `bcuceCAP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
