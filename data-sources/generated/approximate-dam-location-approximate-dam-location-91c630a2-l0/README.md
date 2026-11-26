# Approximate Dam Location

WorldWideView Rust data-source package for `arcgis.91c630a20146.l0`.

ArcGIS FeatureServer layer 'Approximate Dam Location' from 'Approximate Dam Location'. The dashed red line is the approximate location of the Bonneville shoreline where it came to overflow point at the low point of the Marsh Creek alluvial fan. The alluvial fan (where it abutted the landslide deposits) was the for the lake, but the dam was not shaped like dam for a modern reservoir. It's not possible to trace the exact position the s

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91c630a201464440b1443bcba878750b
- Service: https://services.arcgis.com/ZzrwjTRez6FJiOq4/arcgis/rest/services/Approximate_Dam_Location/FeatureServer
- Layer: `Approximate Dam Location` (`esriGeometryPolyline`)
- Owner: `mackenziecope`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
