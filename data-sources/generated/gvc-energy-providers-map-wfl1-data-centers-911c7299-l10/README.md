# GVC Energy Providers Map — Data Centers

WorldWideView Rust data-source package for `arcgis.911c729942b8.l10`.

ArcGIS FeatureServer layer 'Data Centers' from 'GVC Energy Providers Map_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=911c729942b8472cb4a5768afa3ddfbd
- Service: https://services3.arcgis.com/fkUwJrsWlc550sAs/arcgis/rest/services/GVC_Energy_Providers_Map_WFL1/FeatureServer
- Layer: `Data Centers` (`esriGeometryPoint`)
- Owner: `brionte@gcvoters.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
