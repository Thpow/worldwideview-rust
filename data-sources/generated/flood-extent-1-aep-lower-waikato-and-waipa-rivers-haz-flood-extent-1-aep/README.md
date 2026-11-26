# Flood Extent (1% AEP) - Lower Waikato and Waipa Rivers — HAZ FLOOD Extent 1 AEP LINE

WorldWideView Rust data-source package for `arcgis.c5941663a9ce.l0`.

ArcGIS FeatureServer layer 'HAZ FLOOD EXTENT 1 AEP LINE' from 'Flood Extent (1% AEP) - Lower Waikato and Waipa Rivers'. Lower Waikato River (Horotiu to Port Waikato = Polygon), Mid Waikato River (Cambridge to Taupiri = Line) and Waipa River (Toa Bridge to Ngaruawahia = Line) 1% Annual Exceedance Probability (return period = 100 years) 2D flood extent.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5941663a9ce49c4bdb60312c0d8e073
- Service: https://services.arcgis.com/2bzQ0Ix3iO7MItUa/arcgis/rest/services/HAZ_FLOOD_EXTENT_1_AEP_OCT_2021/FeatureServer
- Layer: `HAZ FLOOD EXTENT 1 AEP LINE` (`esriGeometryPolyline`)
- Owner: `WaikatoRegionalCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
