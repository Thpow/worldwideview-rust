# Monitored U.S. Volcanoes — Monitored Volcanoes

WorldWideView Rust data-source package for `arcgis.d8a570f84f8e.l0`.

ArcGIS FeatureServer layer 'Monitored Volcanoes' from 'Monitored U.S. Volcanoes'. This layer presents the current collection of monitored U.S. volcano information from the USGS National Volcano Early Warning System (NVEWS) program in partnership with the Smithsonian Institution Global Volcanism Program (GVP).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8a570f84f8e402e957301606ed1ae62
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Monitored_Global_USGS_Volcanos/FeatureServer
- Layer: `Monitored Volcanoes` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
