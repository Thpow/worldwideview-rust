# Tropical Tree Cover — Tropical Tree Cover polygons

WorldWideView Rust data-source package for `arcgis.a72920c18d85.l0`.

ArcGIS FeatureServer layer 'Tropical_Tree_Cover_polygons' from 'Tropical Tree Cover'. Displays tree extent at the ten-meter scale and tree cover at the half hectare scale to enable accurate monitoring of trees in urban areas, agricultural lands, and in open canopy and dry forest ecosystems. Visit this page and scroll down to "Download the Tropical Tree Cover data" for instructions on using this download page: https://www.globalfores

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a72920c18d854bd1b622c6d1ee44e2f5
- Service: https://services2.arcgis.com/g8WusZB13b9OegfU/arcgis/rest/services/Tropical_Tree_Cover/FeatureServer
- Layer: `Tropical_Tree_Cover_polygons` (`esriGeometryPolygon`)
- Owner: `GlobalForestWatch`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
