# Wastewater Plugs

WorldWideView Rust data-source package for `arcgis.61e4551b7747.l0`.

ArcGIS FeatureServer layer 'Wastewater Plugs' from 'Wastewater Plugs'. This layer contains the Plugs in the wastewater system in the City of Round Rock.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61e4551b77474966aae6387ffdc9fe00
- Service: https://services.arcgis.com/KaARkuoKF9vrGr3P/arcgis/rest/services/Wastewater_Plugs/FeatureServer
- Layer: `Wastewater Plugs` (`esriGeometryPoint`)
- Owner: `roundrockgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
