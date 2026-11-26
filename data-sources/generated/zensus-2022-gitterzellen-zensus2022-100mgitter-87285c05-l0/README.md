# Zensus 2022 - Gitterzellen — Zensus2022 100mGitter

WorldWideView Rust data-source package for `arcgis.87285c05ac3b.l0`.

ArcGIS FeatureServer layer 'Zensus2022_100mGitter' from 'Zensus 2022 - Gitterzellen'. Einwohnerzahl, Altersklassen, Haushaltsgröße, Miete, Eigentümerquote, Leerstandsquote, Gebäude nach Baujahr, Heizungsart & Energieträger Deutschlands gemäss Zensus 2022, dargestellt in 100m, 1km und 10km Gitterzellen. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=87285c05ac3b498a8cbf257c3c23a37d
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/Zensus2022_grid_final/FeatureServer
- Layer: `Zensus2022_100mGitter` (`esriGeometryPolygon`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
