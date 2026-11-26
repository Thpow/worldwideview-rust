# Original Tornado Alley

WorldWideView Rust data-source package for `arcgis.5bc9a2707e9c.l0`.

ArcGIS FeatureServer layer 'Original_Tornado_Alley' from 'Original_Tornado_Alley'. Original Tornado Alley approximate state boundaries based on image from Northern Illinois University. (2018, October 17). Study: U.S. Tornado frequency shifting eastward from Great Plains. Northern Illinois University Accessed September 24, 2023. https://newsroom.niu.edu/study-u-s-tornado-frequency-shifting-eastward-from-great-plains/ and Finch, A.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5bc9a2707e9c42f9adb8eb3595af8214
- Service: https://services2.arcgis.com/e0g9Bn7svpwwjKVO/arcgis/rest/services/Original_Tornado_Alley/FeatureServer
- Layer: `Original_Tornado_Alley` (`esriGeometryPolygon`)
- Owner: `jcooney1@harpercollege.edu_GeographyDept`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
