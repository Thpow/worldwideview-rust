# USGS 24k Quads - NMMR Version — Quads 24k

WorldWideView Rust data-source package for `arcgis.05e4bdb1206c.l0`.

ArcGIS FeatureServer layer 'Quads 24k' from 'USGS 24k Quads - NMMR Version'. USGS 7.5' topographic quadrangle map boundaries for use in locating mine maps. This dataset has been modified from the original USGS National Map Indices dataset by the NMMR and is not intended to be used for any purpose other than locating mine maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05e4bdb1206c444ca9cb6cc8a6bbe65e
- Service: https://services.arcgis.com/Vsy5ieu7PwNdunLd/arcgis/rest/services/24k_Quads/FeatureServer
- Layer: `Quads 24k` (`esriGeometryPolygon`)
- Owner: `gis_osmre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
