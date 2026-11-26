# Robben Island — rrwr

WorldWideView Rust data-source package for `arcgis.1b760cc657e0.l0`.

ArcGIS FeatureServer layer 'rrwr' from 'Robben Island_WFL1'. This web map displays a 1:10 000 topographical representation of Robben Island. The map includes key features such as coastline, beaches, coastal rocks, road classes, buildings, residential areas, vegetation types, places of interest, and utility structures including the solar farm. The data was digitized from recent imagery and styled to resemble 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b760cc657e04ad9949bac18446923c9
- Service: https://services3.arcgis.com/GMycIhSIBQnnjV35/arcgis/rest/services/Robben_Island_WFL1/FeatureServer
- Layer: `rrwr` (`esriGeometryPoint`)
- Owner: `NYWGIF001@myuct.ac.za_uctagol`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
