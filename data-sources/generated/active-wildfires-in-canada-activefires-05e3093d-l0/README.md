# Active Wildfires in Canada — activefires

WorldWideView Rust data-source package for `arcgis.05e3093da99b.l0`.

ArcGIS FeatureServer layer 'activefires' from 'Active Wildfires in Canada'. This dataset displays active wildfire locations collected from fire management agencies (provinces, territories and Parks Canada) coordinated by the Canadian Interagency Forest Fire Centre (CIFFC) and Natural Resources Canada (NRCan) || Ce jeu de données, affiche les emplacements des feux de forêt actifs recueillis par les organismes de gestion des

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05e3093da99b4d36badd53538b388d9b
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/activefires/FeatureServer
- Layer: `activefires` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
