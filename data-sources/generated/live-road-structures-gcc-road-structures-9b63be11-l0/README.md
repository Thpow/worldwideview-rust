# Live Road Structures — GCC Road Structures

WorldWideView Rust data-source package for `arcgis.9b63be1169ef.l0`.

ArcGIS FeatureServer layer 'GCC Road Structures' from 'Live_Road_Structures'. Extract from the Glasgow City Council, RMS, Structure Management System (SMS) showing the following information; Bridges, Tunnels, Underpasses and Aqueducts owned by GCC Bridges with signed weight Bridges, Tunnels, Underpasses and Aqueducts with signed weights

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b63be1169ef491181e4cfeaa3875f6a
- Service: https://utility.arcgis.com/usrsvcs/servers/9b63be1169ef491181e4cfeaa3875f6a/rest/services/AGOL/Live_Road_Structures/FeatureServer
- Layer: `GCC Road Structures` (`esriGeometryPoint`)
- Owner: `GlasgowGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
