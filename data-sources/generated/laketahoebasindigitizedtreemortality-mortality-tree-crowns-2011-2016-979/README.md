# Lake Tahoe Basin Digitized Tree Mortality

WorldWideView Rust data-source package for `arcgis.9795a2983549.l0`.

ArcGIS FeatureServer layer 'Mortality Tree Crowns 2011 - 2016' from 'LakeTahoeBasinDigitizedTreeMortality'. Locations of all trees that died between 2011 and 2016 in select areas of the Lake Tahoe Basin

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9795a298354946dba5c47927e75f3e4f
- Service: https://services3.arcgis.com/QCH1Le0vwRIyplqB/arcgis/rest/services/LakeTahoeBasinDigitizedTreeMortality/FeatureServer
- Layer: `Mortality Tree Crowns 2011 - 2016` (`esriGeometryPolygon`)
- Owner: `tomdilts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
