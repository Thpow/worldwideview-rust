# Hydrogeological Regions of Alberta — Regions

WorldWideView Rust data-source package for `arcgis.45f520640939.l0`.

ArcGIS FeatureServer layer 'Regions' from 'Hydrogeological Regions of Alberta'. A feature layer showing the hydrogeological regions of Alberta. Each region has unique groundwater conditions considering regional geology, physiography, and climate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45f5206409394287ae4a414eaa5323c0
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/New_Regions_UPDATE_UPDATE/FeatureServer
- Layer: `Regions` (`esriGeometryPolygon`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
